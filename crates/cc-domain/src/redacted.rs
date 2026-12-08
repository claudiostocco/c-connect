//! Secret-masking wrapper to prevent sensitive data from leaking into logs or error messages (`RNF-19`).

use std::fmt;

/// Placeholder string emitted whenever a [`Redacted`] value is formatted.
pub const REDACTED_PLACEHOLDER: &str = "[REDACTED]";

/// Wrapper type that masks its inner value in both [`fmt::Debug`] and [`fmt::Display`].
///
/// Use this wrapper whenever sensitive values (such as passwords, administrative credentials,
/// keys, or clipboard payloads) may cross logging or diagnostic boundaries.
///
/// # Examples
///
/// ```
/// use cc_domain::redacted::Redacted;
///
/// let secret = Redacted::new("super-secret-password");
/// assert_eq!(format!("{secret}"), "[REDACTED]");
/// assert_eq!(format!("{secret:?}"), "[REDACTED]");
/// assert_eq!(*secret.expose(), "super-secret-password");
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct Redacted<T>(T);

impl<T> Redacted<T> {
    /// Wraps a sensitive value so that formatting it always yields `[REDACTED]`.
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    /// Explicitly borrows the inner value when authorized business logic needs it.
    #[must_use]
    pub const fn expose(&self) -> &T {
        &self.0
    }

    /// Consumes the wrapper and returns the inner value.
    #[must_use]
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> From<T> for Redacted<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl<T> fmt::Debug for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(REDACTED_PLACEHOLDER)
    }
}

impl<T> fmt::Display for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(REDACTED_PLACEHOLDER)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacted_masks_debug_and_display_output() {
        let secret = Redacted::new("Admin@2026!Secret");

        let display_out = format!("{secret}");
        let debug_out = format!("{secret:?}");

        assert_eq!(display_out, REDACTED_PLACEHOLDER);
        assert_eq!(debug_out, REDACTED_PLACEHOLDER);
        assert!(!display_out.contains("Admin@2026!Secret"));
        assert!(!debug_out.contains("Admin@2026!Secret"));
    }

    #[test]
    fn redacted_exposes_inner_value_only_explicitly() {
        let secret = Redacted::from(String::from("clipboard-sensitive-token"));

        assert_eq!(secret.expose(), "clipboard-sensitive-token");
        assert_eq!(secret.into_inner(), "clipboard-sensitive-token");
    }
}
