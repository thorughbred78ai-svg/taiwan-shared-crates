//! URL/XML escaping and safe stdin-configured `curl -K -` upstream fetcher.

/// RFC 3986 percent-encoding for query parameter values.
pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Escape special XML/HTML characters (`&`, `<`, `>`, `"`, `'`).
pub fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Escape a value for a double-quoted `curl -K -` config entry.
/// Rejects control characters (`\r`, `\n`, `\0`) to prevent directive injection.
pub fn curl_escape(s: &str) -> Result<String, String> {
    if s.chars().any(|c| c == '\r' || c == '\n' || c == '\0') {
        return Err("curl config value contains forbidden control character".into());
    }
    Ok(s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Options for [`curl_fetch`] / [`curl_text_retry`].
#[cfg(feature = "curl-async")]
#[derive(Debug, Clone)]
pub struct CurlConfig {
    pub timeout_secs: u64,
    pub user_agent: String,
    pub headers: Vec<(String, String)>,
    pub compressed: bool,
    pub follow_redirects: bool,
}

#[cfg(feature = "curl-async")]
impl Default for CurlConfig {
    fn default() -> Self {
        Self {
            timeout_secs: 30,
            user_agent: "taiwan-open-data/0.1 (open source; MIT)".into(),
            headers: vec![("Accept".into(), "application/json".into())],
            compressed: true,
            follow_redirects: false,
        }
    }
}

#[cfg(feature = "curl-async")]
#[derive(Debug, Clone)]
pub struct CurlResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Build the stdin config passed to `curl -K -` so URLs and headers
/// (which may carry API keys) never appear in argv or process lists.
#[cfg(feature = "curl-async")]
pub fn build_curl_config(url: &str, cfg: &CurlConfig) -> Result<String, String> {
    let mut out = String::new();
    out.push_str("silent\nshow-error\n");
    if cfg.compressed {
        out.push_str("compressed\n");
    }
    if cfg.follow_redirects {
        out.push_str("location\n");
    }
    out.push_str(&format!("max-time = {}\n", cfg.timeout_secs.max(1)));
    out.push_str(&format!("user-agent = \"{}\"\n", curl_escape(&cfg.user_agent)?));
    for (k, v) in &cfg.headers {
        let header = format!("{}: {}", k.trim(), v.trim());
        out.push_str(&format!("header = \"{}\"\n", curl_escape(&header)?));
    }
    out.push_str("write-out = \"\\n%{http_code}\"\n");
    out.push_str(&format!("url = \"{}\"\n", curl_escape(url)?));
    Ok(out)
}

/// Fetch `url` via `curl -K -` and return `(HTTP status, raw body bytes)`.
#[cfg(feature = "curl-async")]
pub async fn curl_fetch(url: &str, cfg: &CurlConfig) -> Result<CurlResponse, String> {
    use tokio::io::AsyncWriteExt;

    let stdin_cfg = build_curl_config(url, cfg)?;
    let mut child = tokio::process::Command::new("curl")
        .args(["-K", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl spawn failed: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(stdin_cfg.as_bytes())
            .await
            .map_err(|e| format!("curl stdin write failed: {e}"))?;
    }

    let out = child
        .wait_with_output()
        .await
        .map_err(|e| format!("curl wait failed: {e}"))?;

    let split_pos = out.stdout.iter().rposition(|&b| b == b'\n');
    let (body, status) = match split_pos {
        Some(i) => {
            let code = std::str::from_utf8(&out.stdout[i + 1..])
                .ok()
                .and_then(|s| s.trim().parse::<u16>().ok())
                .unwrap_or(0);
            (out.stdout[..i].to_vec(), code)
        }
        None => (out.stdout, 0),
    };

    if status == 0 {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            format!("upstream empty response (curl exit {:?})", out.status.code())
        } else {
            err
        });
    }

    Ok(CurlResponse { status, body })
}

/// Fetch UTF-8 text with simple retry for empty/transient upstream responses.
/// Set `expect_json = true` to retry if an HTTP 200 body does not start with `{` or `[`.
#[cfg(feature = "curl-async")]
pub async fn curl_text_retry(
    url: &str,
    cfg: &CurlConfig,
    retries: usize,
    expect_json: bool,
) -> Result<String, String> {
    let mut last_err = String::new();
    for attempt in 0..=retries {
        if attempt > 0 {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        }
        match curl_fetch(url, cfg).await {
            Ok(resp) => {
                if resp.body.is_empty() {
                    last_err = format!("upstream empty body (HTTP {})", resp.status);
                    continue;
                }
                let text = String::from_utf8(resp.body)
                    .map_err(|e| format!("upstream not utf8: {e}"))?;
                if expect_json && resp.status == 200 {
                    let trimmed = text.trim_start();
                    if !trimmed.starts_with('[') && !trimmed.starts_with('{') {
                        last_err = "upstream returned non-JSON body".into();
                        continue;
                    }
                }
                return Ok(text);
            }
            Err(e) => {
                last_err = e;
            }
        }
    }
    Err(last_err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_and_xml_escape() {
        assert_eq!(url_encode("台北市 A+B"), "%E5%8F%B0%E5%8C%97%E5%B8%82%20A%2BB");
        assert_eq!(url_encode("a-z_0.9~"), "a-z_0.9~");
        assert_eq!(xml_escape("<a>\"b&c'\"</a>"), "&lt;a&gt;&quot;b&amp;c&apos;&quot;&lt;/a&gt;");
    }

    #[test]
    fn curl_escape_blocks_injection() {
        assert_eq!(curl_escape("a\"b\\c").unwrap(), "a\\\"b\\\\c");
        assert!(curl_escape("https://example.com\noutput = /tmp/x").is_err());
        assert!(curl_escape("https://example.com\rfoo").is_err());
        assert!(curl_escape("abc\0def").is_err());
    }

    #[cfg(feature = "curl-async")]
    #[test]
    fn curl_config_formats_headers_and_url() {
        let cfg = CurlConfig {
            timeout_secs: 15,
            user_agent: "demo/1.0".into(),
            headers: vec![("X-API-Key".into(), "k\"1".into())],
            compressed: true,
            follow_redirects: false,
        };
        let rendered = build_curl_config("https://example.com/api?a=1", &cfg).unwrap();
        assert!(rendered.contains("max-time = 15\n"));
        assert!(rendered.contains("header = \"X-API-Key: k\\\"1\"\n"));
        assert!(rendered.contains("url = \"https://example.com/api?a=1\"\n"));
    }
}
