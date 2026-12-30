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
- `ai-guardrails` inspects caller-provided text in memory only:
  redaction findings carry byte spans (never raw values), injection
  findings carry pattern ids (never attacker text), the prompt
  registry stores hashes and lengths (never prompt text), and the
  built-in eval cases are synthetic.
  `ai-guardrails` 只在記憶體檢視呼叫端文字：遮蔽 finding 只有位元組
  區間（不含原文）、注入 finding 只有樣式 id（不含攻擊文字）、
  prompt 登錄只存雜湊與長度（不存原文）、內建評測案例皆為合成資料。
