//! Human-readable duration parsing for job schedules.

use core::fmt;
use core::time::Duration;

/// Error returned when parsing a human-readable duration fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseDurationError {
    /// Input was empty or contained only whitespace.
    Empty,
    /// A numeric value was missing, invalid, or negative.
    InvalidNumber,
    /// A unit suffix was missing or unrecognised.
    UnknownUnit(String),
    /// The resulting duration overflowed [`Duration`].
    Overflow,
}

impl fmt::Display for ParseDurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("duration must not be empty"),
            Self::InvalidNumber => f.write_str("invalid duration number"),
            Self::UnknownUnit(u) => write!(f, "unknown duration unit: {u}"),
            Self::Overflow => f.write_str("duration overflow"),
        }
    }
}

impl core::error::Error for ParseDurationError {}

/// Parses a compound duration string such as `"1h 5m"`, `"2m30s"`, or `"250ms"`.
///
/// # Errors
///
/// Returns [`ParseDurationError`] on empty input, invalid numbers, unknown
/// units, or overflow.
pub fn parse_duration(input: &str) -> Result<Duration, ParseDurationError> {
    let s = input.trim();
    if s.is_empty() {
        return Err(ParseDurationError::Empty);
    }

    let mut total = Duration::ZERO;
    let bytes = s.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }

        let num_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == num_start {
            return Err(ParseDurationError::InvalidNumber);
        }
        let value: u64 = s[num_start..i]
            .parse()
            .map_err(|_| ParseDurationError::InvalidNumber)?;

        let unit_start = i;
        while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
            i += 1;
        }
        let unit = &s[unit_start..i];
        let part = match unit {
            "ms" => Duration::from_millis(value),
            "s" => Duration::from_secs(value),
            "m" => value
                .checked_mul(60)
                .map(Duration::from_secs)
                .ok_or(ParseDurationError::Overflow)?,
            "h" => value
                .checked_mul(3600)
                .map(Duration::from_secs)
                .ok_or(ParseDurationError::Overflow)?,
            other => return Err(ParseDurationError::UnknownUnit(other.to_owned())),
        };

        total = total
            .checked_add(part)
            .ok_or(ParseDurationError::Overflow)?;
    }

    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_and_compound_durations() {
        assert_eq!(parse_duration("250ms"), Ok(Duration::from_millis(250)));
        assert_eq!(parse_duration("15s"), Ok(Duration::from_secs(15)));
        assert_eq!(parse_duration("2m 30s"), Ok(Duration::from_secs(150)));
        assert_eq!(parse_duration("1h5m"), Ok(Duration::from_secs(3900)));
        assert_eq!(parse_duration("  1m   2s  "), Ok(Duration::from_secs(62)));
    }

    #[test]
    fn rejects_invalid_inputs() {
        assert_eq!(parse_duration(""), Err(ParseDurationError::Empty));
        assert_eq!(parse_duration("   "), Err(ParseDurationError::Empty));
        assert_eq!(parse_duration("-5s"), Err(ParseDurationError::InvalidNumber));
        assert_eq!(parse_duration("abc"), Err(ParseDurationError::InvalidNumber));
        assert_eq!(
            parse_duration("10x"),
            Err(ParseDurationError::UnknownUnit("x".to_owned()))
        );
        assert_eq!(
            parse_duration("10"),
            Err(ParseDurationError::UnknownUnit(String::new()))
        );
    }

    #[test]
    fn rejects_overflow() {
        let huge = format!("{}h", u64::MAX);
        assert_eq!(parse_duration(&huge), Err(ParseDurationError::Overflow));
    }
}
