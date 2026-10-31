use serde_json::{Map, Value};

pub(crate) const MAX_PATH_BYTES: usize = 4096;

pub(crate) fn check_path(path: &str) -> Result<(), &'static str> {
    if path.len() > MAX_PATH_BYTES {
        return Err("editor path exceeds 4096 byte limit");
    }
    Ok(())
}

pub(crate) struct Request(Map<String, Value>);

impl Request {
    pub(crate) fn parse(source: &str) -> Result<Self, &'static str> {
        let value = objective_oxide::evidence_json::parse(source)
            .map_err(|_| "editor request must be valid JSON with unique object keys")?;
        let Value::Object(fields) = value else {
            return Err("editor request must be a JSON object");
        };
        for key in ["id", "method", "path", "source", "text", "query"] {
            if fields.get(key).is_some_and(|value| !value.is_string()) {
                return Err("editor text fields must be strings");
            }
        }
        if let Some(path) = fields.get("path").and_then(Value::as_str) {
            check_path(path)?;
        }
        for key in [
            "line",
            "column",
            "startLine",
            "startColumn",
            "endLine",
            "endColumn",
        ] {
            if let Some(value) = fields.get(key) {
                if value
                    .as_u64()
                    .and_then(|value| usize::try_from(value).ok())
                    .filter(|value| *value > 0)
                    .is_none()
                {
                    return Err("editor positions must be positive integers within platform range");
                }
            }
        }
        Ok(Self(fields))
    }

    pub(crate) fn string(&self, key: &str) -> Option<&str> {
        self.0.get(key)?.as_str()
    }

    pub(crate) fn position(&self, key: &str) -> Option<usize> {
        usize::try_from(self.0.get(key)?.as_u64()?).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_budget_counts_decoded_utf8_bytes_not_characters_or_json_escape_bytes() {
        for path in [
            "a".repeat(MAX_PATH_BYTES),
            "\u{00e9}".repeat(MAX_PATH_BYTES / 2),
        ] {
            let request = Request::parse(&serde_json::json!({"path":path}).to_string()).unwrap();
            assert_eq!(request.string("path"), Some(path.as_str()));
            assert!(Request::parse(&serde_json::json!({"path":path + "x"}).to_string()).is_err());
        }
        let escaped = format!(
            r#"{{"p\u0061th":"{}"}}"#,
            "\\u00e9".repeat(MAX_PATH_BYTES / 2)
        );
        assert_eq!(
            Request::parse(&escaped)
                .unwrap()
                .string("path")
                .unwrap()
                .len(),
            MAX_PATH_BYTES
        );
        assert!(Request::parse("{}").is_ok());
        assert!(Request::parse(r#"{"path":""}"#).is_ok());
    }

    #[test]
    fn response_strings_round_trip_all_json_controls_and_unicode() {
        let controls = (0u8..32).map(char::from).collect::<String>() + "\"\\\u{00e9}\u{1f600}";
        let error: Value =
            serde_json::from_str(&crate::lsp_error_response(&controls, &controls)).unwrap();
        assert_eq!(error["id"], controls);
        assert_eq!(error["error"], controls);
        let formatted: Value = serde_json::from_str(&crate::lsp_formatting_response(
            &controls,
            "memory.oox",
            "fn main() {}",
        ))
        .unwrap();
        assert_eq!(formatted["id"], controls);
        assert_eq!(formatted["ok"], true);
        let diagnostic = crate::lsp_diagnostic_json(&format!("{controls}:1:1: {controls}"));
        assert!(serde_json::from_str::<Value>(&diagnostic)
            .unwrap()
            .is_object());
        assert_eq!(
            serde_json::from_str::<String>(&crate::lsp_json_string(&controls)).unwrap(),
            controls
        );
    }

    #[test]
    fn requires_one_object_with_unique_keys_and_valid_json_syntax() {
        for invalid in [
            "[]",
            "null",
            "true",
            "\"text\"",
            "{} trailing",
            "{}{}",
            r#"{"method":"didOpen""#,
            r#"{"method":"didOpen","method":"didClose"}"#,
            r#"{"method":"didOpen","m\u0065thod":"didClose"}"#,
            r#"{"extra":{"source":"a","source":"b"}}"#,
            r#"{"source":"\q"}"#,
            r#"{"source":"\uD800"}"#,
            r#"{"column":01}"#,
        ] {
            assert!(Request::parse(invalid).is_err(), "accepted {invalid}");
        }
        let deep = format!("{{\"extra\":{}0{}}}", "[".repeat(200), "]".repeat(200));
        assert!(Request::parse(&deep).is_err());
    }

    #[test]
    fn validates_optional_types_and_complete_positive_platform_integer_positions() {
        for field in ["id", "method", "path", "source", "text", "query"] {
            for value in ["null", "false", "1", "[]", "{}"] {
                assert!(Request::parse(&format!("{{\"{field}\":{value}}}")).is_err());
            }
        }
        for field in [
            "line",
            "column",
            "startLine",
            "startColumn",
            "endLine",
            "endColumn",
        ] {
            for value in [
                "null",
                "true",
                "\"1\"",
                "0",
                "-0",
                "-1",
                "1.5",
                "1.0",
                "1e2",
                "18446744073709551616",
            ] {
                assert!(
                    Request::parse(&format!("{{\"{field}\":{value}}}")).is_err(),
                    "{field}={value}"
                );
            }
            let request = Request::parse(&format!("{{\"{field}\":{}}}", usize::MAX)).unwrap();
            assert_eq!(request.position(field), Some(usize::MAX));
        }
        assert!(Request::parse("{}").is_ok());
    }

    #[test]
    fn decodes_standard_escapes_and_uses_only_top_level_fields() {
        let request = Request::parse(r#"{"extra":{"method":"didClose","path":"wrong"},"method":"diagnostics","source":"\u00e9\uD83D\uDE00\b\f\/","column":2}"#).unwrap();
        assert_eq!(request.string("method"), Some("diagnostics"));
        assert_eq!(request.string("path"), None);
        assert_eq!(
            request.string("source"),
            Some("\u{00e9}\u{1f600}\u{0008}\u{000c}/")
        );
        assert_eq!(request.position("column"), Some(2));
    }
}
