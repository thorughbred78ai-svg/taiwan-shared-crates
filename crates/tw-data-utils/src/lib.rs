//! Shared data utilities for Taiwan open-data Rust services.
//! 台灣開放資料服務共用工具：CSV、日期換算、URL/XML 跳脫、安全 `curl -K -` 上游抓取。
//! Creator: HHHuang. License: MIT.

pub mod csv;
pub mod date;
pub mod http;

pub use csv::{csv_escape, csv_escape_formula_guard, parse_csv, row_to_csv_line};
pub use date::{civil_from_days, days_from_civil, format_iso_date, now_epoch, parse_date_days, taipei_date_str};
pub use http::{curl_escape, url_encode, xml_escape};

#[cfg(feature = "curl-async")]
pub use http::{build_curl_config, curl_fetch, curl_text_retry, CurlConfig, CurlResponse};
