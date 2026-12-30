# Security / 資安

- No keys or personal data in this repo; services read credentials only
  from local environment files (mode `600`), never from code or chat.
  本 repo 無金鑰與個資；憑證只放本機環境檔（權限 600），不進程式碼或聊天。
- Default bind is loopback (`127.0.0.1`); expose explicitly if needed.
  預設綁定 loopback，需對外時再明確設定。
- `ai-judge-core` queue files are written mode `0600` and replaced
  atomically; callers must not enqueue secrets or personal data.
  離線佇列檔權限 600 且原子替換；呼叫端不得放入機密或個資。
- Dependencies are scanned with RustSec (`cargo audit`) on every batch;
  report issues via GitHub issues on this repository.
  每批次以 RustSec（`cargo audit`）掃描依賴；問題請開 GitHub issue。
