//! Minimal RFC 4180-style CSV helpers with UTF-8 BOM stripping.

/// Escape a single CSV field when it contains `,`, `"`, `\n`, or `\r`.
pub fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Always quote a CSV field and guard against spreadsheet formula injection
/// by prefixing dangerous leading characters (`=`, `+`, `@`, and optionally `-`)
/// with a single quote `'`.
pub fn csv_escape_formula_guard(s: &str, guard_minus: bool) -> String {
    let escaped = s.replace('"', "\"\"");
    let dangerous = escaped.starts_with(['=', '+', '@']) || (guard_minus && escaped.starts_with('-'));
    if dangerous {
        format!("\"'{escaped}\"")
    } else {
        format!("\"{escaped}\"")
    }
}

/// Join a slice of fields into a single CSV line (without trailing newline).
pub fn row_to_csv_line(fields: &[&str]) -> String {
    fields
        .iter()
        .map(|f| csv_escape(f))
        .collect::<Vec<_>>()
        .join(",")
}

/// Parse CSV text into rows of fields.
///
/// Strips a leading UTF-8 BOM (`\u{feff}`), unescapes doubled quotes (`""`),
/// handles `\r\n` and `\n`, preserves embedded newlines inside quoted fields,
/// and skips completely blank rows.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();

    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else {
            match c {
                '"' if field.is_empty() => in_quotes = true,
                ',' => row.push(std::mem::take(&mut field)),
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    if row.iter().any(|f| !f.trim().is_empty()) {
                        rows.push(row);
                    }
                    row = Vec::new();
                }
                '\r' => {}
                _ => field.push(c),
            }
        }
    }

    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        if row.iter().any(|f| !f.trim().is_empty()) {
            rows.push(row);
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_and_join_roundtrip() {
        assert_eq!(csv_escape("plain"), "plain");
        assert_eq!(csv_escape("a,b"), "\"a,b\"");
        assert_eq!(csv_escape("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_escape("line1\nline2"), "\"line1\nline2\"");
        assert_eq!(csv_escape("cr\rhere"), "\"cr\rhere\"");
        assert_eq!(row_to_csv_line(&["id", "a,b", "ok"]), "id,\"a,b\",ok");
    }

    #[test]
    fn parse_bom_quotes_crlf_and_blanks() {
        let input = "\u{feff}id,name,note\r\n\r\n1,\"Taipei, TW\",\"said \"\"hi\"\"\"\r\n2,Taoyuan,\"multi\nline\"\n";
        let rows = parse_csv(input);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0], vec!["id", "name", "note"]);
        assert_eq!(rows[1], vec!["1", "Taipei, TW", "said \"hi\""]);
        assert_eq!(rows[2], vec!["2", "Taoyuan", "multi\nline"]);
    }

    #[test]
    fn formula_guard_quotes_and_prefixes() {
        assert_eq!(csv_escape_formula_guard("=SUM(A1)", true), "\"'=SUM(A1)\"");
        assert_eq!(csv_escape_formula_guard("-0.5", true), "\"'-0.5\"");
        assert_eq!(csv_escape_formula_guard("-0.5", false), "\"-0.5\"");
        assert_eq!(csv_escape_formula_guard("a\"b", false), "\"a\"\"b\"");
    }

    #[test]
    fn parse_empty_and_no_trailing_newline() {
        assert!(parse_csv("").is_empty());
        assert!(parse_csv("\r\n  , \n").is_empty());
        assert_eq!(parse_csv("a,b"), vec![vec!["a", "b"]]);
    }
}
