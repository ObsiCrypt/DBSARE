//! Shared Rust foundation contract primitives. No privileged operations live here.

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
        validate_bounded_text(&message, 1024, "error message")?;
        Ok(Self {
            schema_version: SCHEMA_VERSION,
            code,
            message,
            retryable,
        })
    }

    pub const fn schema_name(&self) -> &'static str {
        "dbsare.error"
    }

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEvent {
    pub schema_version: u32,
    pub actor: String,
    pub event: String,
    pub target: String,
    pub result: String,
    pub timestamp: String,
    pub correlation_id: Option<String>,
}

impl AuditEvent {
    pub fn new(
        actor: impl Into<String>,
        event: impl Into<String>,
        target: impl Into<String>,
        result: impl Into<String>,
        timestamp: impl Into<String>,
        correlation_id: Option<String>,
    ) -> Result<Self, &'static str> {
        let actor = actor.into();
        let event = event.into();
        let target = target.into();
        let result = result.into();
        let timestamp = timestamp.into();
        validate_bounded_text(&actor, 256, "audit actor")?;
        validate_bounded_text(&event, 256, "audit event")?;
        validate_bounded_text(&target, 1024, "audit target")?;
        validate_bounded_text(&result, 256, "audit result")?;
        validate_bounded_text(&timestamp, 64, "audit timestamp")?;
        if !is_rfc3339_timestamp(&timestamp) {
            return Err("audit timestamp must be RFC3339");
        }
        if correlation_id.as_deref().is_some_and(|id| !is_uuid_v4(id)) {
            return Err("correlation_id must be a canonical UUIDv4");
        }
        Ok(Self {
            schema_version: SCHEMA_VERSION,
            actor,
            event,
            target,
            result,
            timestamp,
            correlation_id,
        })
    }

    pub const fn schema_name(&self) -> &'static str {
        "dbsare.audit-event"
    }

    pub fn to_json(&self) -> String {
        let correlation = self
            .correlation_id
            .as_deref()
            .map(|id| format!("\"{}\"", escape_json_string(id)))
            .unwrap_or_else(|| "null".to_owned());
        format!(
            "{{\"schema\":\"{}\",\"schema_version\":{},\"actor\":\"{}\",\"event\":\"{}\",\"target\":\"{}\",\"result\":\"{}\",\"timestamp\":\"{}\",\"correlation_id\":{}}}",
            self.schema_name(),
            self.schema_version,
            escape_json_string(&self.actor),
            escape_json_string(&self.event),
            escape_json_string(&self.target),
            escape_json_string(&self.result),
            escape_json_string(&self.timestamp),
            correlation,
        )
    }
}

fn validate_bounded_text(
    value: &str,
    max_chars: usize,
    field: &'static str,
) -> Result<(), &'static str> {
    let length = value.chars().count();
    if length == 0 || length > max_chars {
        return Err(field);
    }
    Ok(())
}

/// Validate the canonical lowercase UUIDv4 representation used by Python.
pub fn is_uuid_v4(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 36
        && bytes[8] == b'-'
        && bytes[13] == b'-'
        && bytes[18] == b'-'
        && bytes[23] == b'-'
        && bytes.iter().enumerate().all(|(index, byte)| {
            if [8, 13, 18, 23].contains(&index) {
                return *byte == b'-';
            }
            byte.is_ascii_digit() || (b'a'..=b'f').contains(byte)
        })
        && bytes[14] == b'4'
        && matches!(bytes[19], b'8' | b'9' | b'a' | b'b')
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
                write!(&mut escaped, "\\u{:04x}", value as u32).expect("String write cannot fail");
            }
            value => escaped.push(value),
        }
    }
    escaped
}

pub fn is_rfc3339_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return false;
    }
    if !bytes[..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || !bytes[8..10].iter().all(u8::is_ascii_digit)
        || !bytes[11..13].iter().all(u8::is_ascii_digit)
        || !bytes[14..16].iter().all(u8::is_ascii_digit)
        || !bytes[17..19].iter().all(u8::is_ascii_digit)
    {
        return false;
    }

    let timezone_start = if bytes.last() == Some(&b'Z') {
        bytes.len() - 1
    } else if bytes.len() >= 25
        && (bytes[bytes.len() - 6] == b'+' || bytes[bytes.len() - 6] == b'-')
        && bytes[bytes.len() - 3] == b':'
        && bytes[bytes.len() - 5..bytes.len() - 3]
            .iter()
            .all(u8::is_ascii_digit)
        && bytes[bytes.len() - 2..]
            .iter()
            .all(u8::is_ascii_digit)
    {
        let offset_hour = two_digits(&bytes[bytes.len() - 5..bytes.len() - 3]);
        let offset_minute = two_digits(&bytes[bytes.len() - 2..]);
        matches!((offset_hour, offset_minute), (Some(hour), Some(minute)) if hour <= 23 && minute <= 59)
            .then_some(bytes.len() - 6)
            .unwrap_or(0)
    } else {
        return false;
    };
    if timezone_start == 0 {
        return false;
    }

    let time_core = &bytes[..timezone_start];
    let fraction_valid = if time_core.len() == 19 {
        true
    } else if time_core.len() > 20 && time_core[19] == b'.' {
        let fraction = &time_core[20..];
        (1..=9).contains(&fraction.len()) && fraction.iter().all(u8::is_ascii_digit)
    } else {
        false
    };

    let month = two_digits(&bytes[5..7]).unwrap_or(0);
    let day = two_digits(&bytes[8..10]).unwrap_or(0);
    let hour = two_digits(&bytes[11..13]).unwrap_or(99);
    let minute = two_digits(&bytes[14..16]).unwrap_or(99);
    let second = two_digits(&bytes[17..19]).unwrap_or(99);
    fraction_valid
        && (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour <= 23
        && minute <= 59
        && second <= 60
}

fn two_digits(value: &[u8]) -> Option<u32> {
    if value.len() != 2 || !value.iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some(u32::from(value[0] - b'0') * 10 + u32::from(value[1] - b'0'))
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
    fn error_serialization_matches_python_fixture() {
        let envelope =
            ErrorEnvelope::new(ErrorCode::Validation, "invalid \"value\"\\path\n", true).unwrap();
        let expected = include_str!("../../../../tests/fixtures/contracts/error_v1.json").trim();
        assert_eq!(envelope.to_json(), expected);
    }

    #[test]
    fn uuid_v4_validation_matches_python_contract() {
        assert!(is_uuid_v4("123e4567-e89b-42d3-a456-426614174000"));
        assert!(!is_uuid_v4("123e4567-e89b-12d3-a456-426614174000"));
        assert!(!is_uuid_v4("123E4567-E89B-42D3-A456-426614174000"));
    }

    #[test]
    fn audit_serialization_matches_python_fixture() {
        let event = AuditEvent::new(
            "core",
            "evidence_ingested",
            "evidence-123",
            "accepted",
            "2026-12-25T00:00:00+00:00",
            Some("123e4567-e89b-42d3-a456-426614174000".to_owned()),
        )
        .unwrap();
        let expected =
            include_str!("../../../../tests/fixtures/contracts/audit_event_v1.json").trim();
        assert_eq!(event.to_json(), expected);
    }

    #[test]
    fn audit_rejects_invalid_correlation_id() {
        assert!(AuditEvent::new(
            "core",
            "event",
            "target",
            "ok",
            "2026-12-25T00:00:00Z",
            Some("not-an-id".to_owned()),
        )
        .is_err());
    }
    
    #[test]
    fn audit_rejects_invalid_timestamp() {
        assert!(AuditEvent::new(
            "core",
            "event",
            "target",
            "ok",
            "not-a-timestamp",
            None,
        )
        .is_err());
    }

}
