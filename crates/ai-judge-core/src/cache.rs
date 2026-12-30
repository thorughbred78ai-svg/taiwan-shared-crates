//! Batch cache （快取批次） for repeated AI judgments.
//!
//! Keys are SHA-256 of `model + whitespace-normalized prompt`; the raw
//! prompt is never stored. Values are the judgment text the caller chose
//! to cache. Bounded capacity with LRU eviction and per-entry TTL, plus
//! batch get/put so a page of items costs one pass, not N lookups.

use crate::sha256_hex;
use serde::Serialize;
use std::collections::HashMap;

pub const DEFAULT_CAPACITY: usize = 1024;
pub const DEFAULT_TTL_SECS: i64 = 3600;

struct Entry {
    value: String,
    expires_at_epoch: i64,
    last_access_seq: u64,
    hits: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CacheStats {
    pub entries: usize,
    pub capacity: usize,
    pub hits: u64,
    pub misses: u64,
    /// `None` before any lookup — cannot judge, not 0%.
    pub hit_rate: Option<f64>,
    pub evictions: u64,
    pub expirations: u64,
}

pub struct JudgeCache {
    entries: HashMap<String, Entry>,
    capacity: usize,
    ttl_secs: i64,
    seq: u64,
    hits: u64,
    misses: u64,
    evictions: u64,
    expirations: u64,
}

impl Default for JudgeCache {
    fn default() -> Self {
        Self::new(DEFAULT_CAPACITY, DEFAULT_TTL_SECS)
    }
}

impl JudgeCache {
    pub fn new(capacity: usize, ttl_secs: i64) -> Self {
        Self {
            entries: HashMap::new(),
            capacity: capacity.max(1),
            ttl_secs,
            seq: 0,
            hits: 0,
            misses: 0,
            evictions: 0,
            expirations: 0,
        }
    }

    /// Hash-only key; whitespace differences in the prompt share an entry.
    pub fn key_for(model: &str, prompt: &str) -> String {
        let normalized: Vec<&str> = prompt.split_whitespace().collect();
        sha256_hex(&[model, &normalized.join(" ")])
    }

    pub fn get(&mut self, model: &str, prompt: &str, now_epoch: i64) -> Option<String> {
        let key = Self::key_for(model, prompt);
        let expired = matches!(self.entries.get(&key), Some(e) if e.expires_at_epoch <= now_epoch);
        if expired {
            self.entries.remove(&key);
            self.expirations += 1;
            self.misses += 1;
            return None;
        }
        self.seq += 1;
        let seq = self.seq;
        match self.entries.get_mut(&key) {
            Some(e) => {
                e.last_access_seq = seq;
                e.hits += 1;
                self.hits += 1;
                Some(e.value.clone())
            }
            None => {
                self.misses += 1;
                None
            }
        }
    }

    /// Store a judgment. Returns false (stores nothing) when TTL <= 0.
    pub fn put(&mut self, model: &str, prompt: &str, value: &str, now_epoch: i64) -> bool {
        if self.ttl_secs <= 0 {
            return false;
        }
        let key = Self::key_for(model, prompt);
        if !self.entries.contains_key(&key) && self.entries.len() >= self.capacity {
            if let Some(lru) = self
                .entries
                .iter()
                .min_by_key(|(_, e)| e.last_access_seq)
                .map(|(k, _)| k.clone())
            {
                self.entries.remove(&lru);
                self.evictions += 1;
            }
        }
        self.seq += 1;
        let seq = self.seq;
        self.entries.insert(
            key,
            Entry {
                value: value.to_string(),
                expires_at_epoch: now_epoch + self.ttl_secs,
                last_access_seq: seq,
                hits: 0,
            },
        );
        true
    }

    /// Batch lookup preserving input order; one stats update per item.
    pub fn get_batch(&mut self, items: &[(&str, &str)], now_epoch: i64) -> Vec<Option<String>> {
        items
            .iter()
            .map(|(m, p)| self.get(m, p, now_epoch))
            .collect()
    }

    /// Batch store; returns how many entries were stored.
    pub fn put_batch(&mut self, items: &[(&str, &str, &str)], now_epoch: i64) -> usize {
        items
            .iter()
            .filter(|(m, p, v)| self.put(m, p, v, now_epoch))
            .count()
    }

    pub fn purge_expired(&mut self, now_epoch: i64) -> usize {
        let before = self.entries.len();
        self.entries.retain(|_, e| e.expires_at_epoch > now_epoch);
        let removed = before - self.entries.len();
        self.expirations += removed as u64;
        removed
    }

    pub fn stats(&self) -> CacheStats {
        let lookups = self.hits + self.misses;
        CacheStats {
            entries: self.entries.len(),
            capacity: self.capacity,
            hits: self.hits,
            misses: self.misses,
            hit_rate: if lookups == 0 {
                None
            } else {
                Some(self.hits as f64 / lookups as f64)
            },
            evictions: self.evictions,
            expirations: self.expirations,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_miss_ttl_and_normalized_key() {
        let mut c = JudgeCache::new(10, 60);
        assert_eq!(c.stats().hit_rate, None); // cannot judge yet
        assert!(c.get("m", "hello   world", 0).is_none());
        assert!(c.put("m", "hello world", "judgment", 0));
        // Whitespace-normalized: same entry.
        assert_eq!(
            c.get("m", "  hello\nworld ", 10).as_deref(),
            Some("judgment")
        );
        // Different model: different entry.
        assert!(c.get("other", "hello world", 10).is_none());
        // Expired at TTL boundary.
        assert!(c.get("m", "hello world", 60).is_none());
        let s = c.stats();
        assert_eq!((s.hits, s.misses, s.expirations), (1, 3, 1));
        assert_eq!(s.hit_rate, Some(0.25));
    }

    #[test]
    fn batch_get_put_preserves_order() {
        let mut c = JudgeCache::default();
        let stored = c.put_batch(&[("m", "a", "1"), ("m", "b", "2")], 0);
        assert_eq!(stored, 2);
        let got = c.get_batch(&[("m", "b"), ("m", "missing"), ("m", "a")], 1);
        assert_eq!(got, vec![Some("2".into()), None, Some("1".into())]);
    }

    #[test]
    fn lru_eviction_and_zero_ttl() {
        let mut c = JudgeCache::new(2, 3600);
        c.put("m", "a", "1", 0);
        c.put("m", "b", "2", 0);
        assert!(c.get("m", "a", 1).is_some()); // a now most-recent
        c.put("m", "c", "3", 2); // evicts b (LRU)
        assert!(c.get("m", "b", 3).is_none());
        assert!(c.get("m", "a", 3).is_some());
        assert_eq!(c.stats().evictions, 1);

        let mut no_store = JudgeCache::new(2, 0);
        assert!(!no_store.put("m", "a", "1", 0));
        assert_eq!(no_store.stats().entries, 0);
    }

    #[test]
    fn purge_expired_counts() {
        let mut c = JudgeCache::new(10, 10);
        c.put_batch(&[("m", "a", "1"), ("m", "b", "2")], 0);
        assert_eq!(c.purge_expired(5), 0);
        assert_eq!(c.purge_expired(10), 2);
        assert_eq!(c.stats().entries, 0);
    }
}
