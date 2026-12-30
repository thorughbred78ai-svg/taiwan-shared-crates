//! Dependency-free civil calendar helpers (Howard Hinnant algorithm).

use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds since Unix epoch (`1970-01-01T00:00:00Z`).
pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Convert Gregorian civil date `(year, month 1..=12, day 1..=31)` to
/// days since Unix epoch (`1970-01-01` -> `0`).
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let mp = ((m + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Convert days since Unix epoch (`1970-01-01` -> `0`) to `(year, month, day)`.
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m as u32, d as u32)
}

/// Format `(year, month, day)` as `"YYYY-MM-DD"`.
pub fn format_iso_date(y: i64, m: u32, d: u32) -> String {
    format!("{y:04}-{m:02}-{d:02}")
}

/// Parse `"YYYY/MM/DD"` or `"YYYY-MM-DD"` into days since Unix epoch.
/// Rejects out-of-range months/days and impossible dates (e.g. Feb 30).
pub fn parse_date_days(s: &str) -> Option<i64> {
    let parts: Vec<&str> = s.trim().split(['/', '-']).collect();
    if parts.len() != 3 {
        return None;
    }
    let y: i64 = parts[0].trim().parse().ok()?;
    let m: u32 = parts[1].trim().parse().ok()?;
    let d: u32 = parts[2].trim().parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let days = days_from_civil(y, m, d);
    if civil_from_days(days) != (y, m, d) {
        return None;
    }
    Some(days)
}

/// Current local date in Asia/Taipei (`UTC+8`) as `"YYYY-MM-DD"`.
pub fn taipei_date_str(epoch_secs: i64) -> String {
    let days = (epoch_secs + 8 * 3600).div_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format_iso_date(y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_and_leap_day_roundtrip() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        for &(y, m, d) in &[
            (1969, 12, 31),
            (2000, 2, 29),
            (2024, 2, 29),
            (2026, 12, 30),
        ] {
            assert_eq!(civil_from_days(days_from_civil(y, m, d)), (y, m, d));
        }
    }

    #[test]
    fn parse_valid_and_invalid_dates() {
        assert_eq!(parse_date_days("1970-01-01"), Some(0));
        assert_eq!(parse_date_days("2026/12/30"), Some(days_from_civil(2026, 12, 30)));
        assert_eq!(parse_date_days("2023-02-29"), None);
        assert_eq!(parse_date_days("2026-13-01"), None);
        assert_eq!(parse_date_days("bad"), None);
    }

    #[test]
    fn taipei_offset_rolls_date_at_16utc() {
        let day0 = days_from_civil(2026, 12, 30) * 86_400;
        assert_eq!(taipei_date_str(day0 + 15 * 3600 + 59 * 60), "2026-12-30");
        assert_eq!(taipei_date_str(day0 + 16 * 3600), "2026-12-31");
    }
}
