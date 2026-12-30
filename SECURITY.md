# Security / 資安

- No keys or personal data in this repo; services read credentials only
  from local environment files (mode `600`), never from code or chat.
  本 repo 無金鑰與個資；憑證只放本機環境檔（權限 600），不進程式碼或聊天。
- Default bind is loopback (`127.0.0.1`); expose explicitly if needed.
  預設綁定 loopback，需對外時再明確設定。
- `ai-judge-core` queue files are written mode `0600` and replaced
  atomically; callers must not enqueue secrets or personal data.
  離線佇列檔權限 600 且原子替換；呼叫端不得放入機密或個資。
- `ai-router` performs no network I/O and holds no keys; confidential
  or personal data is never escalated to cloud providers, and
  high-risk/irreversible actions always require human confirmation.
  `ai-router` 無網路 I/O、不持有金鑰；機密／個資永不升級雲端，
  高風險／不可逆動作一律人工確認。
- `ai-guardrails` findings and eval reports never contain raw secret
  values or attacker text (spans and pattern ids only); the prompt
  registry stores SHA-256 hashes, not prompt text. Detection is
  pattern-based: no signal does not guarantee safety, and empty or
  unknown inputs are cannot-judge, never a pass.
  `ai-guardrails` 的 finding 與評測報告不含原始機密或攻擊文字
  （只有區間與樣式 id）；prompt 登錄只存雜湊。偵測為樣式比對，
  無訊號不保證安全，空輸入／未知一律無法判讀、不假裝通過。
- Dependencies are scanned with RustSec (`cargo audit`) on every batch;
  report issues via GitHub issues on this repository.
  每批次以 RustSec（`cargo audit`）掃描依賴；問題請開 GitHub issue。
