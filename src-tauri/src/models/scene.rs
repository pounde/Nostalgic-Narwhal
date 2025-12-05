//! Scene types: floors, buildings, zones.

use serde::{Deserialize, Serialize};

/// A floor within a building.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FloorPlan {
    pub id: String,
    pub name: String,
    /// Z range (min, max) for this floor in meters.
    pub z_range: (f64, f64),
    /// Boundary polygons (can be empty initially).
    pub boundaries: Vec<Polygon>,
    /// Markers that define this floor.
    pub marker_ids: Vec<String>,
}

impl FloorPlan {
    pub fn new(id: impl Into<String>, name: impl Into<String>, z_min: f64, z_max: f64) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            z_range: (z_min, z_max),
            boundaries: Vec::new(),
            marker_ids: Vec::new(),
        }
    }

    /// Check if a z coordinate falls within this floor.
    pub fn contains_z(&self, z: f64) -> bool {
        z >= self.z_range.0 && z < self.z_range.1
    }
}

/// Simple 2D polygon for boundaries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Polygon {
    /// Points in order (x, y).
    pub points: Vec<(f64, f64)>,
}

/// A building containing multiple floors.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Building {
    pub id: String,
    pub name: String,
    pub floors: Vec<FloorPlan>,
}

impl Building {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            floors: Vec::new(),
        }
    }

    /// Find which floor a z coordinate belongs to.
    pub fn floor_for_z(&self, z: f64) -> Option<&FloorPlan> {
        self.floors.iter().find(|f| f.contains_z(z))
    }

    /// Add a floor, keeping floors sorted by z_range.
    pub fn add_floor(&mut self, floor: FloorPlan) {
        self.floors.push(floor);
        self.floors.sort_by(|a, b| {
            a.z_range
                .0
                .partial_cmp(&b.z_range.0)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }
}

/// A defined zone for geofencing/alerts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Zone {
    pub id: String,
    pub name: String,
    pub floor_id: Option<String>,
    pub boundary: Polygon,
    pub zone_type: ZoneType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ZoneType {
    Normal,
    Hazard,
    RestrictedEntry,
    SafeZone,
}
