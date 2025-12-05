//! WebSocket data adapter.

use serde::Deserialize;

use super::{AdapterCapabilities, AdapterError, RawDataAdapter};
use crate::models::{Observation, PartialPosition};

/// Message format expected from WebSocket sources.
#[derive(Debug, Deserialize)]
pub struct WebSocketMessage {
    pub beacon_id: String,
    pub source_id: String,
    pub x: f64,
    pub y: f64,
    pub z: Option<f64>,
    pub confidence: Option<f64>,
    pub timestamp: Option<String>,
}

/// Adapter for WebSocket JSON messages.
pub struct WebSocketAdapter {
    capabilities: AdapterCapabilities,
}

impl WebSocketAdapter {
    pub fn new() -> Self {
        Self {
            capabilities: AdapterCapabilities {
                provides_3d: true,
                provides_velocity: false,
                confidence_available: true,
            },
        }
    }
}

impl Default for WebSocketAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl RawDataAdapter for WebSocketAdapter {
    fn adapt(&self, raw: &[u8]) -> Result<Vec<Observation>, AdapterError> {
        // Try to parse as a single message or array of messages
        let text =
            std::str::from_utf8(raw).map_err(|e| AdapterError::ParseError(e.to_string()))?;

        // Try array first
        if let Ok(messages) = serde_json::from_str::<Vec<WebSocketMessage>>(text) {
            return Ok(messages.into_iter().map(message_to_observation).collect());
        }

        // Try single message
        let msg: WebSocketMessage =
            serde_json::from_str(text).map_err(|e| AdapterError::ParseError(e.to_string()))?;

        Ok(vec![message_to_observation(msg)])
    }

    fn capabilities(&self) -> AdapterCapabilities {
        self.capabilities.clone()
    }

    fn name(&self) -> &str {
        "WebSocket JSON Adapter"
    }
}

fn message_to_observation(msg: WebSocketMessage) -> Observation {
    let position = match msg.z {
        Some(z) => PartialPosition::ThreeD { x: msg.x, y: msg.y, z },
        None => PartialPosition::TwoD { x: msg.x, y: msg.y },
    };

    let mut obs = Observation::new(msg.beacon_id, msg.source_id, position);

    if let Some(c) = msg.confidence {
        obs = obs.with_confidence(c);
    }

    if let Some(ts) = msg.timestamp {
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&ts) {
            obs = obs.with_timestamp(dt.with_timezone(&chrono::Utc));
        }
    }

    obs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_single_message() {
        let adapter = WebSocketAdapter::new();
        let json = r#"{"beacon_id":"ff-01","source_id":"recv-1","x":1.5,"y":2.5,"z":3.0}"#;

        let observations = adapter.adapt(json.as_bytes()).unwrap();
        assert_eq!(observations.len(), 1);
        assert_eq!(observations[0].beacon_id, "ff-01");
    }

    #[test]
    fn test_parse_array() {
        let adapter = WebSocketAdapter::new();
        let json = r#"[
            {"beacon_id":"ff-01","source_id":"recv-1","x":1.0,"y":2.0,"z":3.0},
            {"beacon_id":"ff-02","source_id":"recv-1","x":4.0,"y":5.0,"z":6.0}
        ]"#;

        let observations = adapter.adapt(json.as_bytes()).unwrap();
        assert_eq!(observations.len(), 2);
    }

    #[test]
    fn test_parse_2d() {
        let adapter = WebSocketAdapter::new();
        let json = r#"{"beacon_id":"ff-01","source_id":"recv-1","x":1.0,"y":2.0}"#;

        let observations = adapter.adapt(json.as_bytes()).unwrap();
        match &observations[0].position {
            PartialPosition::TwoD { x, y } => {
                assert_eq!(*x, 1.0);
                assert_eq!(*y, 2.0);
            }
            _ => panic!("Expected 2D position"),
        }
    }

    #[test]
    fn test_with_confidence() {
        let adapter = WebSocketAdapter::new();
        let json =
            r#"{"beacon_id":"ff-01","source_id":"recv-1","x":1.0,"y":2.0,"z":3.0,"confidence":0.85}"#;

        let observations = adapter.adapt(json.as_bytes()).unwrap();
        assert_eq!(observations[0].raw_confidence, Some(0.85));
    }
}
