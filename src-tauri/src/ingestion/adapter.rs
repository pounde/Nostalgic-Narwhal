//! Data adapter trait and capabilities.

use crate::models::Observation;
use thiserror::Error;

/// Errors that can occur during data adaptation.
#[derive(Debug, Error)]
pub enum AdapterError {
    #[error("Invalid data format: {0}")]
    InvalidFormat(String),

    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("Connection error: {0}")]
    ConnectionError(String),
}

/// Capabilities of a data adapter.
#[derive(Debug, Clone)]
pub struct AdapterCapabilities {
    /// Does this adapter provide z coordinates?
    pub provides_3d: bool,
    /// Does this adapter compute velocity?
    pub provides_velocity: bool,
    /// Does this adapter provide confidence values?
    pub confidence_available: bool,
}

impl Default for AdapterCapabilities {
    fn default() -> Self {
        Self {
            provides_3d: true,
            provides_velocity: false,
            confidence_available: false,
        }
    }
}

/// Trait for adapting raw data into normalized observations.
pub trait RawDataAdapter: Send + Sync {
    /// Convert raw data bytes into observations.
    fn adapt(&self, raw: &[u8]) -> Result<Vec<Observation>, AdapterError>;

    /// Get the capabilities of this adapter.
    fn capabilities(&self) -> AdapterCapabilities;

    /// Get a human-readable name for this adapter.
    fn name(&self) -> &str;
}
