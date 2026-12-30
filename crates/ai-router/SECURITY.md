# Security / 資安

- No network I/O, no API keys, no personal data in this crate.
  本 crate 無網路 I/O、無金鑰、無個資。
- Confidential / personal-data requests are never escalated to cloud
  providers; cloud keys (if a consumer uses one) stay in the
  consumer's own config with mode 600, never in source or chat.
  機密／個資永不升級雲端；雲端金鑰只留使用端設定（600），不入
  原始碼、不經聊天傳遞。
- AI output is advisory. High/Critical risk and irreversible actions
  require human confirmation; cannot_judge never means safe.
  AI 輸出僅供參考；高風險與不可逆動作須人工確認，無法判讀不
  代表安全。
- Report issues to the maintainer (HHHuang) via the repository.
  問題請經 repo 回報維護者（HHHuang）。
