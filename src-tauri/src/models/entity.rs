//! Tracked entity types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use super::{Position3D, Vector3D};

/// Type of marker placed in the scene.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type")]
pub enum MarkerType {
    ReferencePoint,
    BoundaryCorner,
    FloorTransition,
    HazardZone,
    EntryPoint,
    Custom { name: String },
}

/// Type of tracked entity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
pub enum EntityType {
    Firefighter {
        role: Option<String>,
        team: Option<String>,
    },
    Marker {
        marker_type: MarkerType,
    },
    Equipment {
        equipment_type: String,
    },
}

/// A fully resolved tracked entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackedEntity {
    pub id: String,
    pub entity_type: EntityType,
    pub position: Position3D,
    pub velocity: Option<Vector3D>,
    pub timestamp: DateTime<Utc>,
    /// Confidence in position (0.0 - 1.0).
    pub confidence: f64,
    /// Extensible metadata.
    pub metadata: HashMap<String, serde_json::Value>,
}

impl TrackedEntity {
    pub fn new_firefighter(id: impl Into<String>, position: Position3D) -> Self {
        Self {
            id: id.into(),
            entity_type: EntityType::Firefighter {
                role: None,
                team: None,
            },
            position,
            velocity: None,
            timestamp: Utc::now(),
            confidence: 1.0,
            metadata: HashMap::new(),
        }
    }

    pub fn new_marker(position: Position3D, marker_type: MarkerType) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            entity_type: EntityType::Marker { marker_type },
            position,
            velocity: None,
            timestamp: Utc::now(),
            confidence: 1.0,
            metadata: HashMap::new(),
        }
    }
}
