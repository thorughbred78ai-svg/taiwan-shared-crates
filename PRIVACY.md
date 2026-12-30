# Privacy / 隱私

- No telemetry, no tracking, no external calls from the shared crates
  themselves; network access is always caller-directed (e.g. a loopback
  model health probe).
  共用 crate 本身無遙測、無追蹤、不主動連外；網路存取皆由呼叫端指定
  （例如 loopback 模型健康檢查）。
- Cache keys are SHA-256 hashes; raw prompts are not stored. Offline
  queue payloads are opaque caller data kept only in the local queue file.
  快取鍵為 SHA-256 雜湊，不儲存原始提示；離線佇列內容為呼叫端資料，
  只保存在本機佇列檔。
