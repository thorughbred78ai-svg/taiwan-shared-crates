//! Offline queue （離線佇列）: when a model endpoint is unreachable, judgment
//! requests wait here with dedup, exponential backoff, and a dead-letter
//! state instead of being dropped or retried in a hot loop.
//!
//! The payload is opaque to this crate. Callers must not enqueue secrets or
//! personal data; the JSONL file is written mode `0600` on Unix and replaced
//! atomically (tmp file + rename) so a crash cannot leave a half queue.

use crate::sha256_hex;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;

pub const DEFAULT_MAX_LEN: usize = 1000;
pub const DEFAULT_MAX_ATTEMPTS: u32 = 5;
pub const DEFAULT_BASE_BACKOFF_SECS: i64 = 30;
pub const MAX_BACKOFF_SECS: i64 = 3600;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueItem {
    /// SHA-256 of `model + payload`; also the dedup/idempotency key.
    pub id: String,
    pub model: String,
    pub payload: String,
    pub enqueued_at_epoch: i64,
    pub attempts: u32,
    pub next_retry_at_epoch: i64,
    pub dead: bool,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EnqueueOutcome {
    Enqueued {
        id: String,
    },
    /// Same model+payload already pending; not queued twice.
    Duplicate {
        id: String,
    },
    /// Pending capacity reached; caller must shed or persist elsewhere.
    Full {
        id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureOutcome {
    Retry {
        attempts: u32,
        next_retry_at_epoch: i64,
    },
    Dead {
        attempts: u32,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct QueueStats {
    pub pending: usize,
    pub due_now: usize,
    pub dead: usize,
    pub total: usize,
}

#[derive(Debug, Clone)]
pub struct OfflineQueue {
    items: Vec<QueueItem>,
    pub max_len: usize,
    pub max_attempts: u32,
    pub base_backoff_secs: i64,
}

impl Default for OfflineQueue {
    fn default() -> Self {
        Self::new(
            DEFAULT_MAX_LEN,
            DEFAULT_MAX_ATTEMPTS,
            DEFAULT_BASE_BACKOFF_SECS,
        )
    }
}

impl OfflineQueue {
    pub fn new(max_len: usize, max_attempts: u32, base_backoff_secs: i64) -> Self {
        Self {
            items: Vec::new(),
            max_len: max_len.max(1),
            max_attempts: max_attempts.max(1),
            base_backoff_secs: base_backoff_secs.max(1),
        }
    }

    pub fn id_for(model: &str, payload: &str) -> String {
        sha256_hex(&[model, payload])
    }

    pub fn enqueue(&mut self, model: &str, payload: &str, now_epoch: i64) -> EnqueueOutcome {
        let id = Self::id_for(model, payload);
        if self.items.iter().any(|i| i.id == id && !i.dead) {
            return EnqueueOutcome::Duplicate { id };
        }
        if self.items.iter().filter(|i| !i.dead).count() >= self.max_len {
            return EnqueueOutcome::Full { id };
        }
        self.items.push(QueueItem {
            id: id.clone(),
            model: model.to_string(),
            payload: payload.to_string(),
            enqueued_at_epoch: now_epoch,
            attempts: 0,
            next_retry_at_epoch: now_epoch,
            dead: false,
            last_error: None,
        });
        EnqueueOutcome::Enqueued { id }
    }

    /// Oldest-first batch ready to attempt now (`limit = 0` returns none).
    pub fn due(&self, now_epoch: i64, limit: usize) -> Vec<QueueItem> {
        self.items
            .iter()
            .filter(|i| !i.dead && i.next_retry_at_epoch <= now_epoch)
            .take(limit)
            .cloned()
            .collect()
    }

    pub fn mark_success(&mut self, id: &str) -> bool {
        let before = self.items.len();
        self.items.retain(|i| i.id != id);
        self.items.len() != before
    }

    pub fn mark_failure(
        &mut self,
        id: &str,
        now_epoch: i64,
        error: Option<String>,
    ) -> Option<FailureOutcome> {
        let item = self.items.iter_mut().find(|i| i.id == id && !i.dead)?;
        item.attempts += 1;
        item.last_error = error;
        if item.attempts >= self.max_attempts {
            item.dead = true;
            return Some(FailureOutcome::Dead {
                attempts: item.attempts,
            });
        }
        let shift = (item.attempts - 1).min(10);
        let delay = (self.base_backoff_secs << shift).min(MAX_BACKOFF_SECS);
        item.next_retry_at_epoch = now_epoch + delay;
        Some(FailureOutcome::Retry {
            attempts: item.attempts,
            next_retry_at_epoch: item.next_retry_at_epoch,
        })
    }

    pub fn dead_letters(&self) -> Vec<QueueItem> {
        self.items.iter().filter(|i| i.dead).cloned().collect()
    }

    /// Manually revive a dead letter after the root cause is fixed.
    pub fn requeue_dead(&mut self, id: &str, now_epoch: i64) -> bool {
        match self.items.iter_mut().find(|i| i.id == id && i.dead) {
            Some(item) => {
                item.dead = false;
                item.attempts = 0;
                item.next_retry_at_epoch = now_epoch;
                item.last_error = None;
                true
            }
            None => false,
        }
    }

    pub fn stats(&self, now_epoch: i64) -> QueueStats {
        QueueStats {
            pending: self.items.iter().filter(|i| !i.dead).count(),
            due_now: self.due(now_epoch, usize::MAX).len(),
            dead: self.items.iter().filter(|i| i.dead).count(),
            total: self.items.len(),
        }
    }

    /// Atomic JSONL save (tmp + rename), mode `0600` on Unix.
    pub fn save_jsonl(&self, path: &Path) -> io::Result<()> {
        use std::io::Write;
        let tmp = path.with_extension("jsonl.tmp");
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts.open(&tmp)?;
        for item in &self.items {
            let line = serde_json::to_string(item)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            writeln!(f, "{line}")?;
        }
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    }

    /// Load JSONL. Missing file = empty queue. Corrupt lines are skipped
    /// and counted (returned), never silently treated as an empty queue.
    pub fn load_jsonl(path: &Path) -> io::Result<(Self, usize)> {
        let mut q = Self::default();
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((q, 0)),
            Err(e) => return Err(e),
        };
        let mut skipped = 0usize;
        for line in text.lines() {
            if line.trim().is_empty() {
                continue;
            }
            match serde_json::from_str::<QueueItem>(line) {
                Ok(item) => q.items.push(item),
                Err(_) => skipped += 1,
            }
        }
        Ok((q, skipped))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedup_full_and_due_batch() {
        let mut q = OfflineQueue::new(2, 3, 30);
        assert!(matches!(
            q.enqueue("m", "a", 0),
            EnqueueOutcome::Enqueued { .. }
        ));
        assert!(matches!(
            q.enqueue("m", "a", 1),
            EnqueueOutcome::Duplicate { .. }
        ));
        assert!(matches!(
            q.enqueue("m", "b", 2),
            EnqueueOutcome::Enqueued { .. }
        ));
        assert!(matches!(
            q.enqueue("m", "c", 3),
            EnqueueOutcome::Full { .. }
        ));
        assert_eq!(q.due(10, 1).len(), 1); // batch limit
        assert_eq!(q.due(10, usize::MAX).len(), 2);
        assert_eq!(q.stats(10).pending, 2);
    }

    #[test]
    fn backoff_then_dead_letter_and_requeue() {
        let mut q = OfflineQueue::new(10, 3, 30);
        let EnqueueOutcome::Enqueued { id } = q.enqueue("m", "x", 0) else {
            panic!()
        };
        assert_eq!(
            q.mark_failure(&id, 0, Some("down".into())),
            Some(FailureOutcome::Retry {
                attempts: 1,
                next_retry_at_epoch: 30
            })
        );
        assert!(q.due(29, 10).is_empty());
        assert_eq!(
            q.mark_failure(&id, 30, None),
            Some(FailureOutcome::Retry {
                attempts: 2,
                next_retry_at_epoch: 90
            })
        );
        assert_eq!(
            q.mark_failure(&id, 90, None),
            Some(FailureOutcome::Dead { attempts: 3 })
        );
        assert_eq!(q.dead_letters().len(), 1);
        assert!(q.due(i64::MAX / 2, 10).is_empty());
        assert!(q.requeue_dead(&id, 1000));
        assert_eq!(q.due(1000, 10).len(), 1);
        assert!(q.mark_success(&id));
        assert_eq!(q.stats(1000).total, 0);
    }

    #[test]
    fn jsonl_roundtrip_and_corrupt_lines_counted() {
        let dir = std::env::temp_dir().join(format!("ai-judge-queue-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("queue.jsonl");
        let mut q = OfflineQueue::default();
        q.enqueue("qwen3.5:0.8b", "demo-payload", 42);
        q.save_jsonl(&path).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        // Append a corrupt line: must be counted, not swallowed.
        use std::io::Write;
        writeln!(
            std::fs::OpenOptions::new()
                .append(true)
                .open(&path)
                .unwrap(),
            "not-json"
        )
        .unwrap();
        let (loaded, skipped) = OfflineQueue::load_jsonl(&path).unwrap();
        assert_eq!(skipped, 1);
        assert_eq!(loaded.stats(100).pending, 1);
        assert_eq!(loaded.due(100, 10)[0].payload, "demo-payload");
        let (empty, skipped) = OfflineQueue::load_jsonl(&dir.join("missing.jsonl")).unwrap();
        assert_eq!((empty.stats(0).total, skipped), (0, 0));
        std::fs::remove_dir_all(&dir).ok();
    }
}
