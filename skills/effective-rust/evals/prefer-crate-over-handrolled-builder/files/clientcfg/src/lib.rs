//! Configuration for an HTTP service client.

use core::fmt;

/// Error returned when a [`ClientConfig`] fails validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// Required `endpoint` field was empty or whitespace-only.
    EmptyEndpoint,
    /// Required `service` field was empty or whitespace-only.
    EmptyService,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyEndpoint => f.write_str("endpoint must not be empty"),
            Self::EmptyService => f.write_str("service must not be empty"),
        }
    }
}

impl core::error::Error for ConfigError {}

/// Configuration values for connecting to an upstream service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfig {
    /// Base URL or host for the upstream service.
    pub endpoint: String,
    /// Logical name of the upstream service.
    pub service: String,
    /// Per-request timeout in milliseconds.
    pub timeout_ms: u64,
    /// Maximum number of retries after transient failures.
    pub max_retries: u8,
    /// Optional `User-Agent` header override.
    pub user_agent: Option<String>,
    /// Whether HTTP redirects should be followed.
    pub follow_redirects: bool,
    /// Whether TLS certificates must be verified.
    pub tls_verify: bool,
}

impl ClientConfig {
    /// Validates required fields on this configuration.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] if `endpoint` or `service` is empty or
    /// whitespace-only.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.endpoint.trim().is_empty() {
            return Err(ConfigError::EmptyEndpoint);
        }
        if self.service.trim().is_empty() {
            return Err(ConfigError::EmptyService);
        }
        Ok(())
    }
}
