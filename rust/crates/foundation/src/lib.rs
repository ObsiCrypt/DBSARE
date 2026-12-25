//! Minimal Rust-side shared contract primitives. No privileged operations live here.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    Configuration,
    Validation,
    NotFound,
    Conflict,
    Unavailable,
    Internal,
    PolicyDenied,
}

impl ErrorCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Configuration => "configuration_error",
            Self::Validation => "validation_error",
            Self::NotFound => "not_found",
            Self::Conflict => "conflict",
            Self::Unavailable => "unavailable",
            Self::Internal => "internal_error",
            Self::PolicyDenied => "policy_denied",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorEnvelope {
    pub schema_version: u32,
    pub code: ErrorCode,
    pub message: String,
    pub retryable: bool,
}

impl ErrorEnvelope {
    pub fn new(
        code: ErrorCode,
        message: impl Into<String>,
        retryable: bool,
    ) -> Result<Self, &'static str> {
        let message = message.into();
        let length = message.chars().count();
        if length == 0 || length > 1024 {
            return Err("error message must contain 1..=1024 characters");
        }
        Ok(Self { schema_version: SCHEMA_VERSION, code, message, retryable })
    }

    pub const fn schema_name(&self) -> &'static str {
        "dbsare.error"
    }

    /// Serialize using the same field names and order as the v1 shared contract.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"schema\":\"{}\",\"schema_version\":{},\"code\":\"{}\",\"message\":\"{}\",\"retryable\":{}}}",
            self.schema_name(),
            self.schema_version,
            self.code.as_str(),
            escape_json_string(&self.message),
            self.retryable,
        )
    }
}

fn escape_json_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\u{08}' => escaped.push_str("\\b"),
            '\u{0C}' => escaped.push_str("\\f"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            value if value <= '\u{1F}' => {
                use std::fmt::Write;
                write!(&mut escaped, "\\u{:04x}", value as u32)
                    .expect("writing to String cannot fail");
            }
            value => escaped.push(value),
        }
    }
    escaped
}

pub const SCHEMA_VERSION: u32 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_codes_match_shared_schema() {
        assert_eq!(ErrorCode::PolicyDenied.as_str(), "policy_denied");
        assert_eq!(ErrorCode::Configuration.as_str(), "configuration_error");
    }

    #[test]
    fn envelope_rejects_invalid_message() {
        assert!(ErrorEnvelope::new(ErrorCode::Validation, "", false).is_err());
        assert!(ErrorEnvelope::new(ErrorCode::Validation, "x".repeat(1025), false).is_err());
    }

    #[test]
    fn envelope_uses_version_one() {
        let envelope = ErrorEnvelope::new(ErrorCode::PolicyDenied, "denied", false).unwrap();
        assert_eq!(envelope.schema_name(), "dbsare.error");
        assert_eq!(envelope.schema_version, SCHEMA_VERSION);
    }

    #[test]
    fn rust_serialization_matches_shared_fixture() {
        let envelope = ErrorEnvelope::new(
            ErrorCode::Validation,
            "invalid \"value\"\\path\n",
            true,
        ).unwrap();
        let expected = include_str!("../../../../tests/fixtures/contracts/error_v1.json").trim();
        assert_eq!(envelope.to_json(), expected);
    }
}
