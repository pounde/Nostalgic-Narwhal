//! Raw observation types from data sources.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{GeoCoordinate, PartialPosition, Position3D};

/// Raw position report from a receiver before processing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawPositionReport {
    pub beacon_id: String,
    pub receiver_id: String,
    pub receiver_gps: Option<GeoCoordinate>,
    pub relative_position: Position3D,
    pub signal_quality: f64,
    pub timestamp: DateTime<Utc>,
}

/// Normalized observation after adapter processing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub beacon_id: String,
    pub source_id: String,
    pub timestamp: DateTime<Utc>,
    pub position: PartialPosition,
    pub raw_confidence: Option<f64>,
}

impl Observation {
    pub fn new(
        beacon_id: impl Into<String>,
        source_id: impl Into<String>,
        position: PartialPosition,
    ) -> Self {
        Self {
            beacon_id: beacon_id.into(),
            source_id: source_id.into(),
            timestamp: Utc::now(),
            position,
            raw_confidence: None,
        }
    }

    pub fn with_confidence(mut self, confidence: f64) -> Self {
        self.raw_confidence = Some(confidence);
        self
    }

    pub fn with_timestamp(mut self, timestamp: DateTime<Utc>) -> Self {
        self.timestamp = timestamp;
        self
    }
}
