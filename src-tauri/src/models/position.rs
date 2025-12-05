//! Position and coordinate types.

use serde::{Deserialize, Serialize};

/// 3D position in local coordinate space.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Position3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// Optional accuracy radius in meters.
    pub accuracy: Option<f64>,
}

impl Position3D {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self {
            x,
            y,
            z,
            accuracy: None,
        }
    }

    pub fn with_accuracy(mut self, accuracy: f64) -> Self {
        self.accuracy = Some(accuracy);
        self
    }

    /// Euclidean distance to another position.
    pub fn distance_to(&self, other: &Position3D) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

/// 3D velocity vector in meters per second.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Vector3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vector3D {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Magnitude of the vector.
    pub fn magnitude(&self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

/// Partial position - may be 2D or 3D depending on data source.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
pub enum PartialPosition {
    TwoD { x: f64, y: f64 },
    ThreeD { x: f64, y: f64, z: f64 },
}

impl PartialPosition {
    /// Convert to full 3D, using default z if only 2D.
    pub fn to_3d(&self, default_z: f64) -> Position3D {
        match self {
            PartialPosition::TwoD { x, y } => Position3D::new(*x, *y, default_z),
            PartialPosition::ThreeD { x, y, z } => Position3D::new(*x, *y, *z),
        }
    }
}

/// Optional GPS coordinate for geo-referencing.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct GeoCoordinate {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: Option<f64>,
}
