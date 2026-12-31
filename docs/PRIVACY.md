# Privacy / 隱私 (hh-pii-v1)

- These shared crates collect nothing: no telemetry, analytics, accounts
  or persistence of personal data. `ai-guardrails` redaction runs locally;
  confidential/personal/unknown-sensitivity material never escalates to
  cloud AI.
- Logs and findings never carry raw personal data or secrets; scanners
  print file/line/type only.
- Derived services must keep a data inventory in their own
  `docs/PRIVACY.md` and follow `docs/PERSONAL-DATA-PROTECTION.md`
  (hh-spec-v5): collect nothing by default, zero-trust API, rate limit +
  cumulative anomaly detection, DLP at every egress.

## 繁體中文
- 本共用 crate 不蒐集個資；遮蔽在本機執行，機密/個資永不送雲端 AI。
- Log 與掃描結果不含原始個資或密鑰，只顯示檔案/行號/類型。
- 衍生服務須於自身 PRIVACY.md 建資料清冊，並遵循個資防護規格。
