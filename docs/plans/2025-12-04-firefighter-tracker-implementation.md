# Firefighter Tracker Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a firefighter tracking application with 3D visualization, pluggable processing pipeline, and collaborative sync.

**Architecture:** Tauri (Rust) core handles all data processing, state management, and sync. Thin WebView frontend with Three.js renders 3D positions. Python emitter generates synthetic test data. Local-first with SQLite sync.

**Tech Stack:** Rust, Tauri, SQLite (rusqlite), WebSocket (tokio-tungstenite), Three.js, Python (uv)

---

## Phase 1: Project Scaffolding

### Task 1.1: Initialize Tauri Project

**Files:**
- Create: `src-tauri/` (Tauri generates this)
- Create: `src/` (frontend)
- Create: `package.json`

**Step 1: Install Tauri CLI**

Run: `cargo install create-tauri-app --locked`

**Step 2: Create Tauri project**

Run: `cargo create-tauri-app --yes --template vanilla-ts firefighter-tracker`

Note: This creates in a subdirectory. We'll move contents to project root.

**Step 3: Move project contents to root**

```bash
mv firefighter-tracker/* .
mv firefighter-tracker/.* . 2>/dev/null || true
rmdir firefighter-tracker
```

**Step 4: Verify structure**

Run: `ls -la src-tauri/src/`
Expected: `lib.rs` and `main.rs` exist

**Step 5: Test build**

Run: `cargo build --manifest-path src-tauri/Cargo.toml`
Expected: Build succeeds

**Step 6: Commit**

```bash
git add -A
git commit -m "feat: initialize Tauri project scaffold"
```

---

### Task 1.2: Add Rust Dependencies

**Files:**
- Modify: `src-tauri/Cargo.toml`

**Step 1: Add dependencies to Cargo.toml**

Add to `[dependencies]` section:

```toml
# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Database
rusqlite = { version = "0.32", features = ["bundled"] }

# Async runtime
tokio = { version = "1", features = ["full"] }

# WebSocket
tokio-tungstenite = "0.24"
futures-util = "0.3"

# Time handling
chrono = { version = "0.4", features = ["serde"] }

# Unique IDs
uuid = { version = "1", features = ["v4", "serde"] }

# Error handling
thiserror = "2.0"
anyhow = "1.0"
```

**Step 2: Verify dependencies resolve**

Run: `cargo check --manifest-path src-tauri/Cargo.toml`
Expected: No errors

**Step 3: Commit**

```bash
git add src-tauri/Cargo.toml
git commit -m "feat: add Rust dependencies"
```

---

### Task 1.3: Initialize Python Emitter Project

**Files:**
- Create: `emitter/pyproject.toml`
- Create: `emitter/src/emitter/__init__.py`
- Create: `emitter/src/emitter/main.py`

**Step 1: Create emitter directory structure**

```bash
mkdir -p emitter/src/emitter
```

**Step 2: Create pyproject.toml**

```toml
[project]
name = "emitter"
version = "0.1.0"
description = "Synthetic data emitter for firefighter tracker"
requires-python = ">=3.11"
dependencies = [
    "websockets>=12.0",
    "click>=8.1",
]

[project.scripts]
emitter = "emitter.main:cli"

[build-system]
requires = ["hatchling"]
build-backend = "hatchling.build"

[tool.hatch.build.targets.wheel]
packages = ["src/emitter"]
```

**Step 3: Create __init__.py**

```python
"""Synthetic data emitter for firefighter tracker."""
```

**Step 4: Create main.py stub**

```python
"""CLI entry point for emitter."""

import click


@click.command()
def cli():
    """Run the firefighter tracking data emitter."""
    click.echo("Emitter not yet implemented")


if __name__ == "__main__":
    cli()
```

**Step 5: Install and verify**

```bash
cd emitter && uv sync && uv run emitter
```
Expected: "Emitter not yet implemented"

**Step 6: Commit**

```bash
git add emitter/
git commit -m "feat: initialize Python emitter project"
```

---

## Phase 2: Core Data Model

### Task 2.1: Define Position Types

**Files:**
- Create: `src-tauri/src/models/mod.rs`
- Create: `src-tauri/src/models/position.rs`
- Modify: `src-tauri/src/lib.rs`

**Step 1: Create models directory**

```bash
mkdir -p src-tauri/src/models
```

**Step 2: Create position.rs**

```rust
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
```

**Step 3: Create models/mod.rs**

```rust
//! Core data models.

pub mod position;

pub use position::*;
```

**Step 4: Update lib.rs to include models**

Add to `src-tauri/src/lib.rs`:

```rust
pub mod models;
```

**Step 5: Verify compilation**

Run: `cargo check --manifest-path src-tauri/Cargo.toml`
Expected: No errors

**Step 6: Commit**

```bash
git add src-tauri/src/models/
git add src-tauri/src/lib.rs
git commit -m "feat: add position and coordinate types"
```

---

### Task 2.2: Define Entity Types

**Files:**
- Create: `src-tauri/src/models/entity.rs`
- Modify: `src-tauri/src/models/mod.rs`

**Step 1: Create entity.rs**

```rust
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
```

**Step 2: Update models/mod.rs**

```rust
//! Core data models.

pub mod entity;
pub mod position;

pub use entity::*;
pub use position::*;
```

**Step 3: Verify compilation**

Run: `cargo check --manifest-path src-tauri/Cargo.toml`
Expected: No errors

**Step 4: Commit**

```bash
git add src-tauri/src/models/
git commit -m "feat: add entity types"
```

---

### Task 2.3: Define Observation Types

**Files:**
- Create: `src-tauri/src/models/observation.rs`
- Modify: `src-tauri/src/models/mod.rs`

**Step 1: Create observation.rs**

```rust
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
```

**Step 2: Update models/mod.rs**

```rust
//! Core data models.

pub mod entity;
pub mod observation;
pub mod position;

pub use entity::*;
pub use observation::*;
pub use position::*;
```

**Step 3: Verify compilation**

Run: `cargo check --manifest-path src-tauri/Cargo.toml`
Expected: No errors

**Step 4: Commit**

```bash
git add src-tauri/src/models/
git commit -m "feat: add observation types"
```

---

### Task 2.4: Define Scene Types (Floor Plans)

**Files:**
- Create: `src-tauri/src/models/scene.rs`
- Modify: `src-tauri/src/models/mod.rs`

**Step 1: Create scene.rs**

```rust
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
```

**Step 2: Update models/mod.rs**

```rust
//! Core data models.

pub mod entity;
pub mod observation;
pub mod position;
pub mod scene;

pub use entity::*;
pub use observation::*;
pub use position::*;
pub use scene::*;
```

**Step 3: Verify compilation**

Run: `cargo check --manifest-path src-tauri/Cargo.toml`
Expected: No errors

**Step 4: Commit**

```bash
git add src-tauri/src/models/
git commit -m "feat: add scene types (floors, buildings, zones)"
```

---

## Phase 3: Local Database

### Task 3.1: Create Database Module Structure

**Files:**
- Create: `src-tauri/src/db/mod.rs`
- Create: `src-tauri/src/db/schema.rs`
- Modify: `src-tauri/src/lib.rs`

**Step 1: Create db directory**

```bash
mkdir -p src-tauri/src/db
```

**Step 2: Create schema.rs with table definitions**

```rust
//! Database schema and migrations.

use rusqlite::Connection;

/// Initialize database schema.
pub fn init_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "
        -- Observations table (append-only)
        CREATE TABLE IF NOT EXISTS observations (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            beacon_id TEXT NOT NULL,
            source_id TEXT NOT NULL,
            timestamp TEXT NOT NULL,
            position_type TEXT NOT NULL,
            x REAL NOT NULL,
            y REAL NOT NULL,
            z REAL,
            confidence REAL,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE INDEX IF NOT EXISTS idx_observations_beacon
            ON observations(beacon_id);
        CREATE INDEX IF NOT EXISTS idx_observations_timestamp
            ON observations(timestamp);

        -- Entities table (current state)
        CREATE TABLE IF NOT EXISTS entities (
            id TEXT PRIMARY KEY,
            entity_type TEXT NOT NULL,
            entity_data TEXT NOT NULL,
            x REAL NOT NULL,
            y REAL NOT NULL,
            z REAL NOT NULL,
            velocity_x REAL,
            velocity_y REAL,
            velocity_z REAL,
            confidence REAL NOT NULL,
            timestamp TEXT NOT NULL,
            metadata TEXT NOT NULL DEFAULT '{}'
        );

        -- Scene data (floors, buildings)
        CREATE TABLE IF NOT EXISTS floors (
            id TEXT PRIMARY KEY,
            building_id TEXT,
            name TEXT NOT NULL,
            z_min REAL NOT NULL,
            z_max REAL NOT NULL,
            boundaries TEXT NOT NULL DEFAULT '[]',
            marker_ids TEXT NOT NULL DEFAULT '[]'
        );

        CREATE TABLE IF NOT EXISTS buildings (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL
        );

        -- Sync tracking
        CREATE TABLE IF NOT EXISTS sync_state (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL,
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );

        -- Pending sync queue
        CREATE TABLE IF NOT EXISTS sync_queue (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            table_name TEXT NOT NULL,
            operation TEXT NOT NULL,
            data TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        ",
    )
}
```

**Step 3: Create db/mod.rs**

```rust
//! Database module for local SQLite storage.

pub mod schema;

use rusqlite::Connection;
use std::path::Path;

pub use schema::init_schema;

/// Open or create the local database.
pub fn open_database(path: impl AsRef<Path>) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;

    // Enable WAL mode for better concurrent access
    conn.execute_batch("PRAGMA journal_mode=WAL;")?;

    // Initialize schema
    init_schema(&conn)?;

    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_in_memory() {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();

        // Verify tables exist
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table'")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        assert!(tables.contains(&"observations".to_string()));
        assert!(tables.contains(&"entities".to_string()));
        assert!(tables.contains(&"floors".to_string()));
    }
}
```

**Step 4: Update lib.rs**

Add to `src-tauri/src/lib.rs`:

```rust
pub mod db;
pub mod models;
```

**Step 5: Run tests**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: Tests pass

**Step 6: Commit**

```bash
git add src-tauri/src/db/
git add src-tauri/src/lib.rs
git commit -m "feat: add database schema and initialization"
```

---

### Task 3.2: Add Observation Repository

**Files:**
- Create: `src-tauri/src/db/observations.rs`
- Modify: `src-tauri/src/db/mod.rs`

**Step 1: Create observations.rs**

```rust
//! Repository for observation storage and retrieval.

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};

use crate::models::{Observation, PartialPosition};

/// Insert an observation into the database.
pub fn insert_observation(conn: &Connection, obs: &Observation) -> rusqlite::Result<i64> {
    let (pos_type, x, y, z) = match &obs.position {
        PartialPosition::TwoD { x, y } => ("2d", *x, *y, None),
        PartialPosition::ThreeD { x, y, z } => ("3d", *x, *y, Some(*z)),
    };

    conn.execute(
        "INSERT INTO observations (beacon_id, source_id, timestamp, position_type, x, y, z, confidence)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            obs.beacon_id,
            obs.source_id,
            obs.timestamp.to_rfc3339(),
            pos_type,
            x,
            y,
            z,
            obs.raw_confidence,
        ],
    )?;

    Ok(conn.last_insert_rowid())
}

/// Get recent observations for a beacon.
pub fn get_recent_observations(
    conn: &Connection,
    beacon_id: &str,
    limit: usize,
) -> rusqlite::Result<Vec<Observation>> {
    let mut stmt = conn.prepare(
        "SELECT beacon_id, source_id, timestamp, position_type, x, y, z, confidence
         FROM observations
         WHERE beacon_id = ?1
         ORDER BY timestamp DESC
         LIMIT ?2",
    )?;

    let rows = stmt.query_map(params![beacon_id, limit], |row| {
        let beacon_id: String = row.get(0)?;
        let source_id: String = row.get(1)?;
        let timestamp_str: String = row.get(2)?;
        let pos_type: String = row.get(3)?;
        let x: f64 = row.get(4)?;
        let y: f64 = row.get(5)?;
        let z: Option<f64> = row.get(6)?;
        let confidence: Option<f64> = row.get(7)?;

        let position = match pos_type.as_str() {
            "3d" => PartialPosition::ThreeD {
                x,
                y,
                z: z.unwrap_or(0.0),
            },
            _ => PartialPosition::TwoD { x, y },
        };

        let timestamp = DateTime::parse_from_rfc3339(&timestamp_str)
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());

        let mut obs = Observation::new(beacon_id, source_id, position).with_timestamp(timestamp);
        if let Some(c) = confidence {
            obs = obs.with_confidence(c);
        }
        Ok(obs)
    })?;

    rows.collect()
}

/// Get all observations since a timestamp.
pub fn get_observations_since(
    conn: &Connection,
    since: DateTime<Utc>,
) -> rusqlite::Result<Vec<Observation>> {
    let mut stmt = conn.prepare(
        "SELECT beacon_id, source_id, timestamp, position_type, x, y, z, confidence
         FROM observations
         WHERE timestamp > ?1
         ORDER BY timestamp ASC",
    )?;

    let rows = stmt.query_map(params![since.to_rfc3339()], |row| {
        let beacon_id: String = row.get(0)?;
        let source_id: String = row.get(1)?;
        let timestamp_str: String = row.get(2)?;
        let pos_type: String = row.get(3)?;
        let x: f64 = row.get(4)?;
        let y: f64 = row.get(5)?;
        let z: Option<f64> = row.get(6)?;
        let confidence: Option<f64> = row.get(7)?;

        let position = match pos_type.as_str() {
            "3d" => PartialPosition::ThreeD {
                x,
                y,
                z: z.unwrap_or(0.0),
            },
            _ => PartialPosition::TwoD { x, y },
        };

        let timestamp = DateTime::parse_from_rfc3339(&timestamp_str)
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());

        let mut obs = Observation::new(beacon_id, source_id, position).with_timestamp(timestamp);
        if let Some(c) = confidence {
            obs = obs.with_confidence(c);
        }
        Ok(obs)
    })?;

    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_schema;

    fn setup_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();
        conn
    }

    #[test]
    fn test_insert_and_retrieve_observation() {
        let conn = setup_db();

        let obs = Observation::new(
            "beacon-1",
            "receiver-1",
            PartialPosition::ThreeD {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
        )
        .with_confidence(0.95);

        let id = insert_observation(&conn, &obs).unwrap();
        assert!(id > 0);

        let retrieved = get_recent_observations(&conn, "beacon-1", 10).unwrap();
        assert_eq!(retrieved.len(), 1);
        assert_eq!(retrieved[0].beacon_id, "beacon-1");
    }

    #[test]
    fn test_2d_observation() {
        let conn = setup_db();

        let obs = Observation::new(
            "beacon-2",
            "receiver-1",
            PartialPosition::TwoD { x: 5.0, y: 6.0 },
        );

        insert_observation(&conn, &obs).unwrap();

        let retrieved = get_recent_observations(&conn, "beacon-2", 10).unwrap();
        assert_eq!(retrieved.len(), 1);
        match retrieved[0].position {
            PartialPosition::TwoD { x, y } => {
                assert_eq!(x, 5.0);
                assert_eq!(y, 6.0);
            }
            _ => panic!("Expected 2D position"),
        }
    }
}
```

**Step 2: Update db/mod.rs**

```rust
//! Database module for local SQLite storage.

pub mod observations;
pub mod schema;

use rusqlite::Connection;
use std::path::Path;

pub use observations::*;
pub use schema::init_schema;

/// Open or create the local database.
pub fn open_database(path: impl AsRef<Path>) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;

    // Enable WAL mode for better concurrent access
    conn.execute_batch("PRAGMA journal_mode=WAL;")?;

    // Initialize schema
    init_schema(&conn)?;

    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_in_memory() {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();

        // Verify tables exist
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table'")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        assert!(tables.contains(&"observations".to_string()));
        assert!(tables.contains(&"entities".to_string()));
        assert!(tables.contains(&"floors".to_string()));
    }
}
```

**Step 3: Run tests**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: All tests pass

**Step 4: Commit**

```bash
git add src-tauri/src/db/
git commit -m "feat: add observation repository"
```

---

## Phase 4: Data Ingestion

### Task 4.1: Define Adapter Trait

**Files:**
- Create: `src-tauri/src/ingestion/mod.rs`
- Create: `src-tauri/src/ingestion/adapter.rs`
- Modify: `src-tauri/src/lib.rs`

**Step 1: Create ingestion directory**

```bash
mkdir -p src-tauri/src/ingestion
```

**Step 2: Create adapter.rs**

```rust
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
```

**Step 3: Create ingestion/mod.rs**

```rust
//! Data ingestion module.

pub mod adapter;

pub use adapter::*;
```

**Step 4: Update lib.rs**

```rust
pub mod db;
pub mod ingestion;
pub mod models;
```

**Step 5: Verify compilation**

Run: `cargo check --manifest-path src-tauri/Cargo.toml`
Expected: No errors

**Step 6: Commit**

```bash
git add src-tauri/src/ingestion/
git add src-tauri/src/lib.rs
git commit -m "feat: define data adapter trait"
```

---

### Task 4.2: Implement WebSocket Adapter

**Files:**
- Create: `src-tauri/src/ingestion/websocket.rs`
- Modify: `src-tauri/src/ingestion/mod.rs`

**Step 1: Create websocket.rs**

```rust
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
```

**Step 2: Update ingestion/mod.rs**

```rust
//! Data ingestion module.

pub mod adapter;
pub mod websocket;

pub use adapter::*;
pub use websocket::*;
```

**Step 3: Run tests**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: All tests pass

**Step 4: Commit**

```bash
git add src-tauri/src/ingestion/
git commit -m "feat: implement WebSocket adapter"
```

---

## Phase 5: Processing Pipeline

### Task 5.1: Define Analyzer Trait

**Files:**
- Create: `src-tauri/src/processing/mod.rs`
- Create: `src-tauri/src/processing/analyzer.rs`
- Modify: `src-tauri/src/lib.rs`

**Step 1: Create processing directory**

```bash
mkdir -p src-tauri/src/processing
```

**Step 2: Create analyzer.rs**

```rust
//! Analyzer trait and output types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::models::TrackedEntity;

/// Severity level for alerts.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

/// Output from an analyzer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AnalyzerOutput {
    Alert {
        severity: Severity,
        entity_id: String,
        message: String,
        expires: Option<DateTime<Utc>>,
    },
    Annotation {
        entity_id: String,
        key: String,
        value: serde_json::Value,
    },
    ZoneEvent {
        entity_id: String,
        zone_id: String,
        event_type: ZoneEventType,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ZoneEventType {
    Entered,
    Exited,
    DwellTimeExceeded,
}

/// State passed to analyzers.
pub struct AnalyzerState<'a> {
    /// Current tracked entities.
    pub entities: &'a [TrackedEntity],
    /// Historical entity states (most recent first).
    pub history: &'a [Vec<TrackedEntity>],
}

/// Trait for pluggable analyzers.
pub trait Analyzer: Send + Sync {
    /// Unique identifier for this analyzer.
    fn id(&self) -> &str;

    /// Human-readable name.
    fn name(&self) -> &str;

    /// Analyze current state and produce outputs.
    fn analyze(&self, state: &AnalyzerState) -> Vec<AnalyzerOutput>;
}
```

**Step 3: Create processing/mod.rs**

```rust
//! Processing pipeline module.

pub mod analyzer;

pub use analyzer::*;
```

**Step 4: Update lib.rs**

```rust
pub mod db;
pub mod ingestion;
pub mod models;
pub mod processing;
```

**Step 5: Verify compilation**

Run: `cargo check --manifest-path src-tauri/Cargo.toml`
Expected: No errors

**Step 6: Commit**

```bash
git add src-tauri/src/processing/
git add src-tauri/src/lib.rs
git commit -m "feat: define analyzer trait"
```

---

### Task 5.2: Implement Velocity Analyzer

**Files:**
- Create: `src-tauri/src/processing/velocity.rs`
- Modify: `src-tauri/src/processing/mod.rs`

**Step 1: Create velocity.rs**

```rust
//! Velocity-based analyzer for motion anomalies.

use chrono::{Duration, Utc};

use super::{Analyzer, AnalyzerOutput, AnalyzerState, Severity};

/// Configuration for velocity analyzer.
#[derive(Debug, Clone)]
pub struct VelocityAnalyzerConfig {
    /// Maximum normal velocity in m/s.
    pub max_normal_velocity: f64,
    /// Minimum movement threshold in m/s (below = stationary).
    pub min_motion_threshold: f64,
    /// Seconds of being stationary before alert.
    pub stationary_alert_secs: i64,
}

impl Default for VelocityAnalyzerConfig {
    fn default() -> Self {
        Self {
            max_normal_velocity: 5.0,    // Running speed
            min_motion_threshold: 0.1,   // Very slow movement
            stationary_alert_secs: 60,   // 1 minute
        }
    }
}

/// Analyzer for velocity-based anomalies.
pub struct VelocityAnalyzer {
    config: VelocityAnalyzerConfig,
}

impl VelocityAnalyzer {
    pub fn new(config: VelocityAnalyzerConfig) -> Self {
        Self { config }
    }
}

impl Default for VelocityAnalyzer {
    fn default() -> Self {
        Self::new(VelocityAnalyzerConfig::default())
    }
}

impl Analyzer for VelocityAnalyzer {
    fn id(&self) -> &str {
        "velocity"
    }

    fn name(&self) -> &str {
        "Velocity Analyzer"
    }

    fn analyze(&self, state: &AnalyzerState) -> Vec<AnalyzerOutput> {
        let mut outputs = Vec::new();

        for entity in state.entities {
            // Check for high velocity
            if let Some(velocity) = &entity.velocity {
                let speed = velocity.magnitude();

                if speed > self.config.max_normal_velocity {
                    outputs.push(AnalyzerOutput::Alert {
                        severity: Severity::Warning,
                        entity_id: entity.id.clone(),
                        message: format!(
                            "Unusually high velocity: {:.1} m/s (threshold: {:.1})",
                            speed, self.config.max_normal_velocity
                        ),
                        expires: Some(Utc::now() + Duration::seconds(30)),
                    });
                }

                // Check for stationary
                if speed < self.config.min_motion_threshold {
                    // Look for how long they've been stationary
                    let stationary_duration = find_stationary_duration(entity, state.history, self.config.min_motion_threshold);

                    if stationary_duration >= self.config.stationary_alert_secs {
                        outputs.push(AnalyzerOutput::Alert {
                            severity: Severity::Critical,
                            entity_id: entity.id.clone(),
                            message: format!(
                                "Stationary for {} seconds",
                                stationary_duration
                            ),
                            expires: None, // Doesn't auto-expire
                        });
                    }
                }
            }
        }

        outputs
    }
}

/// Find how long an entity has been stationary.
fn find_stationary_duration(
    current: &crate::models::TrackedEntity,
    history: &[Vec<crate::models::TrackedEntity>],
    threshold: f64,
) -> i64 {
    let mut duration_secs = 0i64;
    let mut last_timestamp = current.timestamp;

    for snapshot in history {
        if let Some(historical) = snapshot.iter().find(|e| e.id == current.id) {
            let speed = historical
                .velocity
                .as_ref()
                .map(|v| v.magnitude())
                .unwrap_or(0.0);

            if speed < threshold {
                duration_secs = (last_timestamp - historical.timestamp).num_seconds().abs();
                last_timestamp = historical.timestamp;
            } else {
                break; // They were moving before this
            }
        } else {
            break;
        }
    }

    duration_secs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Position3D, TrackedEntity, Vector3D};

    #[test]
    fn test_high_velocity_alert() {
        let analyzer = VelocityAnalyzer::default();

        let mut entity = TrackedEntity::new_firefighter("ff-01", Position3D::new(0.0, 0.0, 0.0));
        entity.velocity = Some(Vector3D::new(10.0, 0.0, 0.0)); // 10 m/s

        let state = AnalyzerState {
            entities: &[entity],
            history: &[],
        };

        let outputs = analyzer.analyze(&state);
        assert_eq!(outputs.len(), 1);
        match &outputs[0] {
            AnalyzerOutput::Alert { severity, message, .. } => {
                assert_eq!(*severity, Severity::Warning);
                assert!(message.contains("high velocity"));
            }
            _ => panic!("Expected alert"),
        }
    }

    #[test]
    fn test_normal_velocity_no_alert() {
        let analyzer = VelocityAnalyzer::default();

        let mut entity = TrackedEntity::new_firefighter("ff-01", Position3D::new(0.0, 0.0, 0.0));
        entity.velocity = Some(Vector3D::new(2.0, 0.0, 0.0)); // 2 m/s - walking

        let state = AnalyzerState {
            entities: &[entity],
            history: &[],
        };

        let outputs = analyzer.analyze(&state);
        assert!(outputs.is_empty());
    }
}
```

**Step 2: Update processing/mod.rs**

```rust
//! Processing pipeline module.

pub mod analyzer;
pub mod velocity;

pub use analyzer::*;
pub use velocity::*;
```

**Step 3: Run tests**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: All tests pass

**Step 4: Commit**

```bash
git add src-tauri/src/processing/
git commit -m "feat: implement velocity analyzer"
```

---

### Task 5.3: Create Processing Pipeline

**Files:**
- Create: `src-tauri/src/processing/pipeline.rs`
- Modify: `src-tauri/src/processing/mod.rs`

**Step 1: Create pipeline.rs**

```rust
//! Processing pipeline that runs multiple analyzers.

use super::{Analyzer, AnalyzerOutput, AnalyzerState};
use crate::models::TrackedEntity;

/// Pipeline that runs multiple analyzers.
pub struct ProcessingPipeline {
    analyzers: Vec<Box<dyn Analyzer>>,
}

impl ProcessingPipeline {
    pub fn new() -> Self {
        Self {
            analyzers: Vec::new(),
        }
    }

    /// Add an analyzer to the pipeline.
    pub fn add_analyzer(&mut self, analyzer: Box<dyn Analyzer>) {
        self.analyzers.push(analyzer);
    }

    /// Remove an analyzer by ID.
    pub fn remove_analyzer(&mut self, id: &str) -> bool {
        let initial_len = self.analyzers.len();
        self.analyzers.retain(|a| a.id() != id);
        self.analyzers.len() < initial_len
    }

    /// Get list of active analyzer IDs.
    pub fn analyzer_ids(&self) -> Vec<&str> {
        self.analyzers.iter().map(|a| a.id()).collect()
    }

    /// Process current state through all analyzers.
    pub fn process(
        &self,
        entities: &[TrackedEntity],
        history: &[Vec<TrackedEntity>],
    ) -> Vec<AnalyzerOutput> {
        let state = AnalyzerState { entities, history };

        self.analyzers
            .iter()
            .flat_map(|analyzer| analyzer.analyze(&state))
            .collect()
    }
}

impl Default for ProcessingPipeline {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Position3D, Vector3D};
    use crate::processing::VelocityAnalyzer;

    #[test]
    fn test_pipeline_with_velocity_analyzer() {
        let mut pipeline = ProcessingPipeline::new();
        pipeline.add_analyzer(Box::new(VelocityAnalyzer::default()));

        assert_eq!(pipeline.analyzer_ids(), vec!["velocity"]);

        let mut entity = TrackedEntity::new_firefighter("ff-01", Position3D::new(0.0, 0.0, 0.0));
        entity.velocity = Some(Vector3D::new(10.0, 0.0, 0.0));

        let outputs = pipeline.process(&[entity], &[]);
        assert!(!outputs.is_empty());
    }

    #[test]
    fn test_remove_analyzer() {
        let mut pipeline = ProcessingPipeline::new();
        pipeline.add_analyzer(Box::new(VelocityAnalyzer::default()));

        assert!(pipeline.remove_analyzer("velocity"));
        assert!(pipeline.analyzer_ids().is_empty());
    }
}
```

**Step 2: Update processing/mod.rs**

```rust
//! Processing pipeline module.

pub mod analyzer;
pub mod pipeline;
pub mod velocity;

pub use analyzer::*;
pub use pipeline::*;
pub use velocity::*;
```

**Step 3: Run tests**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: All tests pass

**Step 4: Commit**

```bash
git add src-tauri/src/processing/
git commit -m "feat: create processing pipeline"
```

---

## Phase 6: State Management

### Task 6.1: Create App State

**Files:**
- Create: `src-tauri/src/state/mod.rs`
- Create: `src-tauri/src/state/app_state.rs`
- Modify: `src-tauri/src/lib.rs`

**Step 1: Create state directory**

```bash
mkdir -p src-tauri/src/state
```

**Step 2: Create app_state.rs**

```rust
//! Application state management.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use chrono::{DateTime, Utc};

use crate::models::{Building, FloorPlan, TrackedEntity};
use crate::processing::{AnalyzerOutput, ProcessingPipeline};

/// Maximum history snapshots to retain.
const MAX_HISTORY_SIZE: usize = 100;

/// Core application state.
pub struct AppState {
    /// Current tracked entities by ID.
    entities: RwLock<HashMap<String, TrackedEntity>>,
    /// Historical snapshots (most recent first).
    history: RwLock<Vec<Vec<TrackedEntity>>>,
    /// Current building/floor scene.
    scene: RwLock<Scene>,
    /// Active alerts.
    alerts: RwLock<Vec<AnalyzerOutput>>,
    /// Processing pipeline.
    pipeline: RwLock<ProcessingPipeline>,
}

/// Scene data: buildings, floors, zones.
#[derive(Default)]
pub struct Scene {
    pub buildings: Vec<Building>,
    pub orphan_floors: Vec<FloorPlan>,
}

impl AppState {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            entities: RwLock::new(HashMap::new()),
            history: RwLock::new(Vec::new()),
            scene: RwLock::new(Scene::default()),
            alerts: RwLock::new(Vec::new()),
            pipeline: RwLock::new(ProcessingPipeline::new()),
        })
    }

    /// Update an entity's state.
    pub fn update_entity(&self, entity: TrackedEntity) {
        let mut entities = self.entities.write().unwrap();
        entities.insert(entity.id.clone(), entity);
    }

    /// Get all current entities.
    pub fn get_entities(&self) -> Vec<TrackedEntity> {
        self.entities.read().unwrap().values().cloned().collect()
    }

    /// Get a specific entity.
    pub fn get_entity(&self, id: &str) -> Option<TrackedEntity> {
        self.entities.read().unwrap().get(id).cloned()
    }

    /// Take a history snapshot of current state.
    pub fn snapshot_history(&self) {
        let entities: Vec<TrackedEntity> = self.entities.read().unwrap().values().cloned().collect();

        let mut history = self.history.write().unwrap();
        history.insert(0, entities);

        // Trim history if too long
        if history.len() > MAX_HISTORY_SIZE {
            history.truncate(MAX_HISTORY_SIZE);
        }
    }

    /// Run processing pipeline on current state.
    pub fn run_pipeline(&self) -> Vec<AnalyzerOutput> {
        let entities = self.get_entities();
        let history = self.history.read().unwrap();

        let pipeline = self.pipeline.read().unwrap();
        let outputs = pipeline.process(&entities, &history);

        // Update alerts
        let mut alerts = self.alerts.write().unwrap();
        for output in &outputs {
            if matches!(output, AnalyzerOutput::Alert { .. }) {
                alerts.push(output.clone());
            }
        }

        // Prune expired alerts
        let now = Utc::now();
        alerts.retain(|alert| {
            if let AnalyzerOutput::Alert { expires: Some(exp), .. } = alert {
                *exp > now
            } else {
                true
            }
        });

        outputs
    }

    /// Get active alerts.
    pub fn get_alerts(&self) -> Vec<AnalyzerOutput> {
        self.alerts.read().unwrap().clone()
    }

    /// Clear an alert by entity ID.
    pub fn clear_alerts_for_entity(&self, entity_id: &str) {
        let mut alerts = self.alerts.write().unwrap();
        alerts.retain(|alert| {
            if let AnalyzerOutput::Alert { entity_id: id, .. } = alert {
                id != entity_id
            } else {
                true
            }
        });
    }

    /// Add a floor to the scene.
    pub fn add_floor(&self, floor: FloorPlan) {
        let mut scene = self.scene.write().unwrap();
        scene.orphan_floors.push(floor);
    }

    /// Get all floors.
    pub fn get_floors(&self) -> Vec<FloorPlan> {
        let scene = self.scene.read().unwrap();
        let mut floors: Vec<FloorPlan> = scene
            .buildings
            .iter()
            .flat_map(|b| b.floors.clone())
            .collect();
        floors.extend(scene.orphan_floors.clone());
        floors
    }

    /// Add an analyzer to the pipeline.
    pub fn add_analyzer(&self, analyzer: Box<dyn crate::processing::Analyzer>) {
        let mut pipeline = self.pipeline.write().unwrap();
        pipeline.add_analyzer(analyzer);
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            entities: RwLock::new(HashMap::new()),
            history: RwLock::new(Vec::new()),
            scene: RwLock::new(Scene::default()),
            alerts: RwLock::new(Vec::new()),
            pipeline: RwLock::new(ProcessingPipeline::new()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Position3D;

    #[test]
    fn test_update_and_get_entity() {
        let state = AppState::new();

        let entity = TrackedEntity::new_firefighter("ff-01", Position3D::new(1.0, 2.0, 3.0));
        state.update_entity(entity);

        let retrieved = state.get_entity("ff-01").unwrap();
        assert_eq!(retrieved.id, "ff-01");
    }

    #[test]
    fn test_history_snapshot() {
        let state = AppState::new();

        let entity = TrackedEntity::new_firefighter("ff-01", Position3D::new(1.0, 2.0, 3.0));
        state.update_entity(entity);
        state.snapshot_history();

        let entity2 = TrackedEntity::new_firefighter("ff-01", Position3D::new(4.0, 5.0, 6.0));
        state.update_entity(entity2);
        state.snapshot_history();

        let history = state.history.read().unwrap();
        assert_eq!(history.len(), 2);
    }
}
```

**Step 3: Create state/mod.rs**

```rust
//! State management module.

pub mod app_state;

pub use app_state::*;
```

**Step 4: Update lib.rs**

```rust
pub mod db;
pub mod ingestion;
pub mod models;
pub mod processing;
pub mod state;
```

**Step 5: Run tests**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: All tests pass

**Step 6: Commit**

```bash
git add src-tauri/src/state/
git add src-tauri/src/lib.rs
git commit -m "feat: create app state management"
```

---

## Phase 7: Tauri Commands (Backend API)

### Task 7.1: Create Tauri Commands

**Files:**
- Create: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/lib.rs`
- Modify: `src-tauri/src/main.rs`

**Step 1: Create commands.rs**

```rust
//! Tauri commands exposed to the frontend.

use std::sync::Arc;
use tauri::State;

use crate::models::{FloorPlan, Position3D, TrackedEntity};
use crate::processing::AnalyzerOutput;
use crate::state::AppState;

/// State wrapper for Tauri.
pub type TauriAppState = Arc<AppState>;

/// Get all current entities.
#[tauri::command]
pub fn get_entities(state: State<TauriAppState>) -> Vec<TrackedEntity> {
    state.get_entities()
}

/// Get a specific entity by ID.
#[tauri::command]
pub fn get_entity(state: State<TauriAppState>, id: String) -> Option<TrackedEntity> {
    state.get_entity(&id)
}

/// Get all active alerts.
#[tauri::command]
pub fn get_alerts(state: State<TauriAppState>) -> Vec<AnalyzerOutput> {
    state.get_alerts()
}

/// Clear alerts for an entity (acknowledge).
#[tauri::command]
pub fn acknowledge_alert(state: State<TauriAppState>, entity_id: String) {
    state.clear_alerts_for_entity(&entity_id);
}

/// Get all floor plans.
#[tauri::command]
pub fn get_floors(state: State<TauriAppState>) -> Vec<FloorPlan> {
    state.get_floors()
}

/// Add a floor plan.
#[tauri::command]
pub fn add_floor(
    state: State<TauriAppState>,
    id: String,
    name: String,
    z_min: f64,
    z_max: f64,
) {
    let floor = FloorPlan::new(id, name, z_min, z_max);
    state.add_floor(floor);
}

/// UI state snapshot for frontend rendering.
#[derive(serde::Serialize)]
pub struct UiState {
    pub entities: Vec<TrackedEntity>,
    pub alerts: Vec<AnalyzerOutput>,
    pub floors: Vec<FloorPlan>,
}

/// Get complete UI state in one call.
#[tauri::command]
pub fn get_ui_state(state: State<TauriAppState>) -> UiState {
    UiState {
        entities: state.get_entities(),
        alerts: state.get_alerts(),
        floors: state.get_floors(),
    }
}
```

**Step 2: Update lib.rs**

```rust
pub mod commands;
pub mod db;
pub mod ingestion;
pub mod models;
pub mod processing;
pub mod state;
```

**Step 3: Read current main.rs to understand structure**

Run: `cat src-tauri/src/main.rs`

**Step 4: Update main.rs**

This depends on what the Tauri template created. The main.rs should be updated to:

```rust
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use firefighter_tracker::commands::*;
use firefighter_tracker::processing::VelocityAnalyzer;
use firefighter_tracker::state::AppState;

fn main() {
    // Initialize app state
    let state = AppState::new();

    // Add default analyzers
    state.add_analyzer(Box::new(VelocityAnalyzer::default()));

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_entities,
            get_entity,
            get_alerts,
            acknowledge_alert,
            get_floors,
            add_floor,
            get_ui_state,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

Note: The exact structure may vary based on Tauri version. Adjust as needed.

**Step 5: Update Cargo.toml package name**

Ensure `src-tauri/Cargo.toml` has:
```toml
[package]
name = "firefighter-tracker"
```

**Step 6: Verify compilation**

Run: `cargo build --manifest-path src-tauri/Cargo.toml`
Expected: Build succeeds

**Step 7: Commit**

```bash
git add src-tauri/src/
git commit -m "feat: add Tauri commands for frontend API"
```

---

## Phase 8: Python Emitter Implementation

### Task 8.1: Implement Data Models

**Files:**
- Create: `emitter/src/emitter/models.py`

**Step 1: Create models.py**

```python
"""Data models for the emitter."""

from dataclasses import dataclass, field
from datetime import datetime, timezone
from enum import Enum
from typing import Optional
import json


@dataclass
class Position3D:
    """3D position in local coordinates."""
    x: float
    y: float
    z: float
    accuracy: Optional[float] = None

    def distance_to(self, other: "Position3D") -> float:
        """Euclidean distance to another position."""
        dx = self.x - other.x
        dy = self.y - other.y
        dz = self.z - other.z
        return (dx * dx + dy * dy + dz * dz) ** 0.5


@dataclass
class Observation:
    """Position observation to send."""
    beacon_id: str
    source_id: str
    x: float
    y: float
    z: Optional[float] = None
    confidence: Optional[float] = None
    timestamp: Optional[str] = None

    def to_json(self) -> str:
        """Convert to JSON string."""
        data = {
            "beacon_id": self.beacon_id,
            "source_id": self.source_id,
            "x": self.x,
            "y": self.y,
        }
        if self.z is not None:
            data["z"] = self.z
        if self.confidence is not None:
            data["confidence"] = self.confidence
        if self.timestamp:
            data["timestamp"] = self.timestamp
        else:
            data["timestamp"] = datetime.now(timezone.utc).isoformat()
        return json.dumps(data)


@dataclass
class BuildingConfig:
    """Configuration for synthetic building."""
    floors: int = 2
    floor_height: float = 3.0  # meters
    width: float = 20.0  # meters
    depth: float = 15.0  # meters


@dataclass
class Entity:
    """A simulated entity."""
    id: str
    position: Position3D
    velocity_x: float = 0.0
    velocity_y: float = 0.0
    velocity_z: float = 0.0

    def to_observation(self, source_id: str) -> Observation:
        """Convert current state to observation."""
        return Observation(
            beacon_id=self.id,
            source_id=source_id,
            x=self.position.x,
            y=self.position.y,
            z=self.position.z,
            confidence=0.95,
        )
```

**Step 2: Verify**

```bash
cd emitter && uv run python -c "from emitter.models import Position3D; print(Position3D(1,2,3))"
```
Expected: `Position3D(x=1, y=2, z=3, accuracy=None)`

**Step 3: Commit**

```bash
git add emitter/src/emitter/models.py
git commit -m "feat: add emitter data models"
```

---

### Task 8.2: Implement Behaviors

**Files:**
- Create: `emitter/src/emitter/behaviors.py`

**Step 1: Create behaviors.py**

```python
"""Entity movement behaviors."""

import math
import random
from abc import ABC, abstractmethod
from dataclasses import dataclass

from .models import Entity, Position3D, BuildingConfig


class Behavior(ABC):
    """Base class for movement behaviors."""

    @abstractmethod
    def step(self, entity: Entity, building: BuildingConfig, dt: float) -> None:
        """Update entity position. dt is time delta in seconds."""
        pass


class RandomWalk(Behavior):
    """Random walk within building bounds."""

    def __init__(self, speed: float = 1.0):
        self.speed = speed  # m/s
        self._direction_change_timer = 0.0
        self._current_dx = 0.0
        self._current_dy = 0.0

    def step(self, entity: Entity, building: BuildingConfig, dt: float) -> None:
        self._direction_change_timer -= dt

        # Change direction periodically
        if self._direction_change_timer <= 0:
            angle = random.uniform(0, 2 * math.pi)
            self._current_dx = math.cos(angle) * self.speed
            self._current_dy = math.sin(angle) * self.speed
            self._direction_change_timer = random.uniform(2.0, 5.0)

        # Update position
        new_x = entity.position.x + self._current_dx * dt
        new_y = entity.position.y + self._current_dy * dt

        # Clamp to building bounds
        new_x = max(0, min(building.width, new_x))
        new_y = max(0, min(building.depth, new_y))

        # Bounce off walls
        if new_x <= 0 or new_x >= building.width:
            self._current_dx *= -1
        if new_y <= 0 or new_y >= building.depth:
            self._current_dy *= -1

        entity.position.x = new_x
        entity.position.y = new_y
        entity.velocity_x = self._current_dx
        entity.velocity_y = self._current_dy


class SearchPattern(Behavior):
    """Systematic search pattern (back and forth)."""

    def __init__(self, speed: float = 0.8, sweep_width: float = 2.0):
        self.speed = speed
        self.sweep_width = sweep_width
        self._direction = 1  # 1 or -1
        self._sweep_progress = 0.0

    def step(self, entity: Entity, building: BuildingConfig, dt: float) -> None:
        # Move in x direction
        entity.position.x += self.speed * self._direction * dt
        entity.velocity_x = self.speed * self._direction

        # Check bounds and switch direction
        if entity.position.x >= building.width or entity.position.x <= 0:
            self._direction *= -1
            entity.position.y += self.sweep_width

            # Reset y if we've covered the building
            if entity.position.y >= building.depth:
                entity.position.y = 0

        entity.position.x = max(0, min(building.width, entity.position.x))
        entity.position.y = max(0, min(building.depth, entity.position.y))


class Stationary(Behavior):
    """Stay in place (for testing alerts)."""

    def step(self, entity: Entity, building: BuildingConfig, dt: float) -> None:
        entity.velocity_x = 0
        entity.velocity_y = 0
        entity.velocity_z = 0


class FloorChange(Behavior):
    """Occasionally change floors."""

    def __init__(self, base_behavior: Behavior, change_interval: float = 30.0):
        self.base = base_behavior
        self.change_interval = change_interval
        self._timer = change_interval

    def step(self, entity: Entity, building: BuildingConfig, dt: float) -> None:
        # Run base behavior
        self.base.step(entity, building, dt)

        # Check for floor change
        self._timer -= dt
        if self._timer <= 0:
            self._timer = self.change_interval + random.uniform(-5, 5)

            # Pick a random floor
            max_z = building.floors * building.floor_height
            new_floor = random.randint(0, building.floors - 1)
            entity.position.z = new_floor * building.floor_height + building.floor_height / 2
```

**Step 2: Verify**

```bash
cd emitter && uv run python -c "
from emitter.behaviors import RandomWalk
from emitter.models import Entity, Position3D, BuildingConfig
e = Entity('test', Position3D(5,5,1.5))
b = BuildingConfig()
rw = RandomWalk()
rw.step(e, b, 0.1)
print(f'Position: {e.position}')
"
```
Expected: Position updated

**Step 3: Commit**

```bash
git add emitter/src/emitter/behaviors.py
git commit -m "feat: add emitter movement behaviors"
```

---

### Task 8.3: Implement WebSocket Transport

**Files:**
- Create: `emitter/src/emitter/transport.py`

**Step 1: Create transport.py**

```python
"""Transport implementations for sending data."""

import asyncio
import json
from abc import ABC, abstractmethod
from typing import List

import websockets

from .models import Observation


class Transport(ABC):
    """Base class for data transport."""

    @abstractmethod
    async def connect(self) -> None:
        """Establish connection."""
        pass

    @abstractmethod
    async def send(self, observations: List[Observation]) -> None:
        """Send observations."""
        pass

    @abstractmethod
    async def close(self) -> None:
        """Close connection."""
        pass


class WebSocketTransport(Transport):
    """WebSocket transport."""

    def __init__(self, url: str):
        self.url = url
        self._ws = None

    async def connect(self) -> None:
        self._ws = await websockets.connect(self.url)
        print(f"Connected to {self.url}")

    async def send(self, observations: List[Observation]) -> None:
        if not self._ws:
            raise RuntimeError("Not connected")

        if len(observations) == 1:
            await self._ws.send(observations[0].to_json())
        else:
            data = json.dumps([json.loads(o.to_json()) for o in observations])
            await self._ws.send(data)

    async def close(self) -> None:
        if self._ws:
            await self._ws.close()
            self._ws = None


class ConsoleTransport(Transport):
    """Print to console (for testing)."""

    async def connect(self) -> None:
        print("Console transport ready")

    async def send(self, observations: List[Observation]) -> None:
        for obs in observations:
            print(obs.to_json())

    async def close(self) -> None:
        pass


class FileTransport(Transport):
    """Write to file (for replay)."""

    def __init__(self, path: str):
        self.path = path
        self._file = None

    async def connect(self) -> None:
        self._file = open(self.path, "w")
        print(f"Writing to {self.path}")

    async def send(self, observations: List[Observation]) -> None:
        if not self._file:
            raise RuntimeError("Not connected")
        for obs in observations:
            self._file.write(obs.to_json() + "\n")
            self._file.flush()

    async def close(self) -> None:
        if self._file:
            self._file.close()
            self._file = None
```

**Step 2: Verify**

```bash
cd emitter && uv run python -c "
import asyncio
from emitter.transport import ConsoleTransport
from emitter.models import Observation

async def test():
    t = ConsoleTransport()
    await t.connect()
    await t.send([Observation('ff-01', 'recv-1', 1.0, 2.0, 3.0)])
    await t.close()

asyncio.run(test())
"
```
Expected: JSON printed to console

**Step 3: Commit**

```bash
git add emitter/src/emitter/transport.py
git commit -m "feat: add emitter transports"
```

---

### Task 8.4: Implement Main CLI

**Files:**
- Modify: `emitter/src/emitter/main.py`

**Step 1: Update main.py**

```python
"""CLI entry point for emitter."""

import asyncio
import random
from typing import List

import click

from .behaviors import Behavior, FloorChange, RandomWalk, SearchPattern, Stationary
from .models import BuildingConfig, Entity, Position3D
from .transport import ConsoleTransport, FileTransport, Transport, WebSocketTransport


def create_entities(count: int, building: BuildingConfig) -> List[Entity]:
    """Create initial entities."""
    entities = []
    for i in range(count):
        x = random.uniform(0, building.width)
        y = random.uniform(0, building.depth)
        floor = random.randint(0, building.floors - 1)
        z = floor * building.floor_height + building.floor_height / 2
        entities.append(Entity(f"ff-{i+1:02d}", Position3D(x, y, z)))
    return entities


def get_behavior(name: str) -> Behavior:
    """Get behavior by name."""
    behaviors = {
        "random": RandomWalk(),
        "search": SearchPattern(),
        "stationary": Stationary(),
    }
    base = behaviors.get(name, RandomWalk())
    # Wrap with floor change capability
    return FloorChange(base)


async def run_emitter(
    transport: Transport,
    entities: List[Entity],
    behaviors: List[Behavior],
    building: BuildingConfig,
    tick_rate: float,
    source_id: str,
):
    """Main emitter loop."""
    await transport.connect()

    try:
        while True:
            # Update all entities
            for entity, behavior in zip(entities, behaviors):
                behavior.step(entity, building, tick_rate)

            # Send observations
            observations = [e.to_observation(source_id) for e in entities]
            await transport.send(observations)

            await asyncio.sleep(tick_rate)
    except KeyboardInterrupt:
        pass
    finally:
        await transport.close()


@click.command()
@click.option("--floors", default=2, help="Number of floors")
@click.option("--floor-height", default=3.0, help="Floor height in meters")
@click.option("--width", default=20.0, help="Building width in meters")
@click.option("--depth", default=15.0, help="Building depth in meters")
@click.option("--entities", default=4, help="Number of entities to simulate")
@click.option(
    "--behavior",
    type=click.Choice(["random", "search", "stationary"]),
    default="random",
    help="Movement behavior",
)
@click.option("--tick-rate", default=0.5, help="Update interval in seconds")
@click.option("--source-id", default="emitter-1", help="Source identifier")
@click.option(
    "--transport",
    type=click.Choice(["console", "websocket", "file"]),
    default="console",
    help="Transport method",
)
@click.option("--ws-url", default="ws://localhost:8080", help="WebSocket URL")
@click.option("--file-path", default="output.jsonl", help="Output file path")
def cli(
    floors: int,
    floor_height: float,
    width: float,
    depth: float,
    entities: int,
    behavior: str,
    tick_rate: float,
    source_id: str,
    transport: str,
    ws_url: str,
    file_path: str,
):
    """Run the firefighter tracking data emitter."""
    building = BuildingConfig(
        floors=floors,
        floor_height=floor_height,
        width=width,
        depth=depth,
    )

    entity_list = create_entities(entities, building)
    behavior_list = [get_behavior(behavior) for _ in entity_list]

    # Create transport
    if transport == "websocket":
        trans: Transport = WebSocketTransport(ws_url)
    elif transport == "file":
        trans = FileTransport(file_path)
    else:
        trans = ConsoleTransport()

    click.echo(f"Starting emitter with {entities} entities")
    click.echo(f"Building: {floors} floors, {width}x{depth}m")
    click.echo(f"Behavior: {behavior}, tick rate: {tick_rate}s")
    click.echo("Press Ctrl+C to stop\n")

    asyncio.run(
        run_emitter(trans, entity_list, behavior_list, building, tick_rate, source_id)
    )


if __name__ == "__main__":
    cli()
```

**Step 2: Test emitter**

```bash
cd emitter && uv run emitter --entities 2 --tick-rate 1 --transport console
```
Expected: JSON observations printed every second. Press Ctrl+C to stop.

**Step 3: Commit**

```bash
git add emitter/src/emitter/main.py
git commit -m "feat: implement emitter CLI"
```

---

## Phase 9: Frontend (3D Visualization)

### Task 9.1: Set Up Frontend Structure

**Files:**
- Modify: `src/index.html`
- Modify: `src/main.ts`
- Create: `src/style.css`

**Step 1: Check current frontend structure**

```bash
ls -la src/
cat src/index.html
```

**Step 2: Install Three.js**

```bash
npm install three @types/three
```

**Step 3: Update index.html**

```html
<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Firefighter Tracker</title>
    <link rel="stylesheet" href="style.css" />
  </head>
  <body>
    <div id="app">
      <div id="viewport"></div>
      <div id="sidebar">
        <h2>Entities</h2>
        <ul id="entity-list"></ul>
        <h2>Alerts</h2>
        <ul id="alert-list"></ul>
        <h2>Floors</h2>
        <div id="floor-controls">
          <button id="add-floor-btn">+ Add Floor</button>
        </div>
        <ul id="floor-list"></ul>
      </div>
      <div id="status-bar">
        <span id="connection-status">Disconnected</span>
      </div>
    </div>
    <script type="module" src="/main.ts"></script>
  </body>
</html>
```

**Step 4: Create style.css**

```css
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

body {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  background: #1a1a2e;
  color: #eee;
  overflow: hidden;
}

#app {
  display: grid;
  grid-template-columns: 1fr 280px;
  grid-template-rows: 1fr 32px;
  height: 100vh;
  width: 100vw;
}

#viewport {
  grid-row: 1;
  grid-column: 1;
  background: #16213e;
}

#sidebar {
  grid-row: 1;
  grid-column: 2;
  background: #0f3460;
  padding: 16px;
  overflow-y: auto;
}

#sidebar h2 {
  font-size: 14px;
  text-transform: uppercase;
  letter-spacing: 1px;
  color: #888;
  margin: 16px 0 8px 0;
}

#sidebar h2:first-child {
  margin-top: 0;
}

#sidebar ul {
  list-style: none;
}

#sidebar li {
  padding: 8px;
  margin: 4px 0;
  background: rgba(255, 255, 255, 0.05);
  border-radius: 4px;
  font-size: 13px;
}

#sidebar li.alert {
  background: rgba(255, 100, 100, 0.2);
  border-left: 3px solid #e94560;
}

#status-bar {
  grid-row: 2;
  grid-column: 1 / -1;
  background: #0f3460;
  padding: 0 16px;
  display: flex;
  align-items: center;
  font-size: 12px;
}

#connection-status {
  color: #888;
}

#connection-status.connected {
  color: #4ecca3;
}

button {
  background: #e94560;
  color: white;
  border: none;
  padding: 8px 16px;
  border-radius: 4px;
  cursor: pointer;
  font-size: 13px;
}

button:hover {
  background: #ff6b6b;
}

#floor-controls {
  margin: 8px 0;
}
```

**Step 5: Commit structure**

```bash
git add src/index.html src/style.css package.json package-lock.json
git commit -m "feat: set up frontend structure and styles"
```

---

### Task 9.2: Implement Three.js Viewport

**Files:**
- Create: `src/viewport.ts`

**Step 1: Create viewport.ts**

```typescript
import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';

export interface EntityData {
  id: string;
  position: { x: number; y: number; z: number };
  entity_type: { type: string };
}

export class Viewport {
  private scene: THREE.Scene;
  private camera: THREE.PerspectiveCamera;
  private renderer: THREE.WebGLRenderer;
  private controls: OrbitControls;
  private entityMeshes: Map<string, THREE.Mesh> = new Map();
  private groundPlane: THREE.Mesh;
  private floorPlanes: THREE.Mesh[] = [];

  constructor(container: HTMLElement) {
    // Scene
    this.scene = new THREE.Scene();
    this.scene.background = new THREE.Color(0x16213e);

    // Camera
    this.camera = new THREE.PerspectiveCamera(
      60,
      container.clientWidth / container.clientHeight,
      0.1,
      1000
    );
    this.camera.position.set(30, 30, 30);
    this.camera.lookAt(0, 0, 0);

    // Renderer
    this.renderer = new THREE.WebGLRenderer({ antialias: true });
    this.renderer.setSize(container.clientWidth, container.clientHeight);
    this.renderer.setPixelRatio(window.devicePixelRatio);
    container.appendChild(this.renderer.domElement);

    // Controls
    this.controls = new OrbitControls(this.camera, this.renderer.domElement);
    this.controls.enableDamping = true;
    this.controls.dampingFactor = 0.05;

    // Lighting
    const ambientLight = new THREE.AmbientLight(0xffffff, 0.6);
    this.scene.add(ambientLight);

    const directionalLight = new THREE.DirectionalLight(0xffffff, 0.8);
    directionalLight.position.set(20, 40, 20);
    this.scene.add(directionalLight);

    // Ground plane (z=0 reference)
    const groundGeometry = new THREE.PlaneGeometry(50, 50);
    const groundMaterial = new THREE.MeshStandardMaterial({
      color: 0x1a1a2e,
      transparent: true,
      opacity: 0.5,
    });
    this.groundPlane = new THREE.Mesh(groundGeometry, groundMaterial);
    this.groundPlane.rotation.x = -Math.PI / 2;
    this.groundPlane.position.y = 0;
    this.scene.add(this.groundPlane);

    // Grid helper
    const gridHelper = new THREE.GridHelper(50, 50, 0x444444, 0x222222);
    this.scene.add(gridHelper);

    // Axes helper
    const axesHelper = new THREE.AxesHelper(5);
    this.scene.add(axesHelper);

    // Handle resize
    window.addEventListener('resize', () => this.onResize(container));

    // Start render loop
    this.animate();
  }

  private onResize(container: HTMLElement) {
    this.camera.aspect = container.clientWidth / container.clientHeight;
    this.camera.updateProjectionMatrix();
    this.renderer.setSize(container.clientWidth, container.clientHeight);
  }

  private animate() {
    requestAnimationFrame(() => this.animate());
    this.controls.update();
    this.renderer.render(this.scene, this.camera);
  }

  updateEntities(entities: EntityData[]) {
    const currentIds = new Set(entities.map((e) => e.id));

    // Remove entities that no longer exist
    for (const [id, mesh] of this.entityMeshes) {
      if (!currentIds.has(id)) {
        this.scene.remove(mesh);
        this.entityMeshes.delete(id);
      }
    }

    // Update or create entities
    for (const entity of entities) {
      let mesh = this.entityMeshes.get(entity.id);

      if (!mesh) {
        // Create new mesh
        const geometry = new THREE.SphereGeometry(0.5, 16, 16);
        const color = this.getEntityColor(entity.entity_type.type);
        const material = new THREE.MeshStandardMaterial({ color });
        mesh = new THREE.Mesh(geometry, material);
        this.scene.add(mesh);
        this.entityMeshes.set(entity.id, mesh);
      }

      // Update position (note: Three.js uses Y-up, our data uses Z-up)
      mesh.position.set(
        entity.position.x,
        entity.position.z, // Z becomes Y in Three.js
        entity.position.y  // Y becomes Z in Three.js
      );
    }
  }

  private getEntityColor(type: string): number {
    switch (type) {
      case 'Firefighter':
        return 0x4ecca3; // Green
      case 'Marker':
        return 0xe94560; // Red
      case 'Equipment':
        return 0xf9ed69; // Yellow
      default:
        return 0xffffff;
    }
  }

  addFloorPlane(z: number, label: string) {
    const geometry = new THREE.PlaneGeometry(50, 50);
    const material = new THREE.MeshStandardMaterial({
      color: 0x4ecca3,
      transparent: true,
      opacity: 0.1,
      side: THREE.DoubleSide,
    });
    const plane = new THREE.Mesh(geometry, material);
    plane.rotation.x = -Math.PI / 2;
    plane.position.y = z; // Z-up to Y-up conversion
    this.scene.add(plane);
    this.floorPlanes.push(plane);
  }

  setCameraPreset(preset: 'orbit' | 'top' | 'front' | 'side') {
    switch (preset) {
      case 'top':
        this.camera.position.set(0, 50, 0);
        break;
      case 'front':
        this.camera.position.set(0, 10, 40);
        break;
      case 'side':
        this.camera.position.set(40, 10, 0);
        break;
      default:
        this.camera.position.set(30, 30, 30);
    }
    this.camera.lookAt(0, 5, 0);
  }
}
```

**Step 2: Verify TypeScript compiles**

```bash
npm run build
```

**Step 3: Commit**

```bash
git add src/viewport.ts
git commit -m "feat: implement Three.js viewport"
```

---

### Task 9.3: Implement Main App

**Files:**
- Modify: `src/main.ts`

**Step 1: Update main.ts**

```typescript
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { Viewport, EntityData } from './viewport';
import './style.css';

interface UiState {
  entities: EntityData[];
  alerts: Alert[];
  floors: Floor[];
}

interface Alert {
  type: string;
  severity?: string;
  entity_id?: string;
  message?: string;
}

interface Floor {
  id: string;
  name: string;
  z_range: [number, number];
}

class App {
  private viewport: Viewport;
  private entityList: HTMLUListElement;
  private alertList: HTMLUListElement;
  private floorList: HTMLUListElement;
  private statusEl: HTMLSpanElement;

  constructor() {
    const container = document.getElementById('viewport')!;
    this.viewport = new Viewport(container);

    this.entityList = document.getElementById('entity-list') as HTMLUListElement;
    this.alertList = document.getElementById('alert-list') as HTMLUListElement;
    this.floorList = document.getElementById('floor-list') as HTMLUListElement;
    this.statusEl = document.getElementById('connection-status') as HTMLSpanElement;

    // Set up event listeners
    document.getElementById('add-floor-btn')?.addEventListener('click', () => {
      this.promptAddFloor();
    });

    // Start polling for state updates
    this.startPolling();

    // Listen for state updates from backend
    this.setupEventListeners();
  }

  private async startPolling() {
    // Poll every 500ms
    setInterval(async () => {
      try {
        const state = await invoke<UiState>('get_ui_state');
        this.updateUi(state);
        this.statusEl.textContent = 'Connected';
        this.statusEl.className = 'connected';
      } catch (err) {
        console.error('Failed to get state:', err);
        this.statusEl.textContent = 'Disconnected';
        this.statusEl.className = '';
      }
    }, 500);
  }

  private async setupEventListeners() {
    // Listen for state_updated events
    await listen<UiState>('state_updated', (event) => {
      this.updateUi(event.payload);
    });

    // Listen for alerts
    await listen<Alert>('alert_triggered', (event) => {
      this.showAlert(event.payload);
    });
  }

  private updateUi(state: UiState) {
    // Update 3D viewport
    this.viewport.updateEntities(state.entities);

    // Update entity list
    this.entityList.innerHTML = state.entities
      .map((e) => {
        const pos = e.position;
        return `<li>
          <strong>${e.id}</strong><br/>
          ${pos.x.toFixed(1)}, ${pos.y.toFixed(1)}, ${pos.z.toFixed(1)}
        </li>`;
      })
      .join('');

    // Update alert list
    this.alertList.innerHTML = state.alerts
      .filter((a) => a.type === 'Alert')
      .map((a) => {
        return `<li class="alert">
          <strong>${a.entity_id}</strong><br/>
          ${a.message}
        </li>`;
      })
      .join('');

    // Update floor list
    this.floorList.innerHTML = state.floors
      .map((f) => {
        return `<li>${f.name} (z: ${f.z_range[0].toFixed(1)} - ${f.z_range[1].toFixed(1)})</li>`;
      })
      .join('');
  }

  private showAlert(alert: Alert) {
    // Could show a toast notification here
    console.log('Alert:', alert);
  }

  private async promptAddFloor() {
    const zMin = prompt('Floor Z minimum (meters):', '0');
    const zMax = prompt('Floor Z maximum (meters):', '3');
    const name = prompt('Floor name:', 'Floor 1');

    if (zMin && zMax && name) {
      try {
        await invoke('add_floor', {
          id: `floor-${Date.now()}`,
          name,
          zMin: parseFloat(zMin),
          zMax: parseFloat(zMax),
        });
        this.viewport.addFloorPlane(parseFloat(zMin), name);
      } catch (err) {
        console.error('Failed to add floor:', err);
      }
    }
  }
}

// Initialize app when DOM is ready
document.addEventListener('DOMContentLoaded', () => {
  new App();
});
```

**Step 2: Update tsconfig if needed**

Ensure `tsconfig.json` includes:
```json
{
  "compilerOptions": {
    "target": "ES2020",
    "module": "ESNext",
    "moduleResolution": "bundler",
    "strict": true,
    "esModuleInterop": true,
    "skipLibCheck": true
  },
  "include": ["src"]
}
```

**Step 3: Build and verify**

```bash
npm run build
```

**Step 4: Commit**

```bash
git add src/main.ts tsconfig.json
git commit -m "feat: implement main app with Tauri integration"
```

---

## Phase 10: Integration & Testing

### Task 10.1: Add WebSocket Server to Tauri

**Files:**
- Create: `src-tauri/src/websocket_server.rs`
- Modify: `src-tauri/src/main.rs`

**Step 1: Create websocket_server.rs**

```rust
//! WebSocket server for receiving data from emitter.

use std::sync::Arc;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use futures_util::StreamExt;

use crate::ingestion::WebSocketAdapter;
use crate::ingestion::RawDataAdapter;
use crate::models::PartialPosition;
use crate::state::AppState;

pub async fn run_websocket_server(state: Arc<AppState>, addr: &str) {
    let listener = TcpListener::bind(addr).await.expect("Failed to bind");
    println!("WebSocket server listening on {}", addr);

    let adapter = WebSocketAdapter::new();

    while let Ok((stream, _)) = listener.accept().await {
        let state = state.clone();
        let adapter = WebSocketAdapter::new();

        tokio::spawn(async move {
            let ws_stream = accept_async(stream).await.expect("WebSocket handshake failed");
            let (_, mut read) = ws_stream.split();

            while let Some(msg) = read.next().await {
                if let Ok(msg) = msg {
                    if let Ok(text) = msg.to_text() {
                        if let Ok(observations) = adapter.adapt(text.as_bytes()) {
                            for obs in observations {
                                // Convert observation to tracked entity
                                let position = match obs.position {
                                    PartialPosition::ThreeD { x, y, z } => {
                                        crate::models::Position3D::new(x, y, z)
                                    }
                                    PartialPosition::TwoD { x, y } => {
                                        crate::models::Position3D::new(x, y, 0.0)
                                    }
                                };

                                let entity = crate::models::TrackedEntity::new_firefighter(
                                    &obs.beacon_id,
                                    position,
                                );
                                state.update_entity(entity);
                            }

                            // Take snapshot and run pipeline
                            state.snapshot_history();
                            let _outputs = state.run_pipeline();
                        }
                    }
                }
            }
        });
    }
}
```

**Step 2: Update main.rs**

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;

mod websocket_server;

use firefighter_tracker::commands::*;
use firefighter_tracker::processing::VelocityAnalyzer;
use firefighter_tracker::state::AppState;

fn main() {
    // Initialize app state
    let state = AppState::new();

    // Add default analyzers
    state.add_analyzer(Box::new(VelocityAnalyzer::default()));

    // Clone for websocket server
    let ws_state = state.clone();

    // Start WebSocket server in background
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(websocket_server::run_websocket_server(
            ws_state,
            "127.0.0.1:8080",
        ));
    });

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_entities,
            get_entity,
            get_alerts,
            acknowledge_alert,
            get_floors,
            add_floor,
            get_ui_state,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**Step 3: Build and verify**

```bash
cargo build --manifest-path src-tauri/Cargo.toml
```

**Step 4: Commit**

```bash
git add src-tauri/src/websocket_server.rs src-tauri/src/main.rs
git commit -m "feat: add WebSocket server for emitter connection"
```

---

### Task 10.2: End-to-End Test

**Step 1: Start the Tauri app**

In terminal 1:
```bash
npm run tauri dev
```

**Step 2: Start the emitter**

In terminal 2:
```bash
cd emitter && uv run emitter --entities 4 --transport websocket --ws-url ws://localhost:8080
```

**Step 3: Verify**

- The Tauri app should show 4 entities in the 3D viewport
- Entities should move around
- Entity list in sidebar should update
- If an entity stops moving for 60s, an alert should appear

**Step 4: Document success**

Once verified working, commit any fixes and document:

```bash
git add -A
git commit -m "test: verify end-to-end integration"
```

---

## Summary

**Phases completed:**
1. Project Scaffolding (Tauri + Python)
2. Core Data Model
3. Local Database
4. Data Ingestion (WebSocket adapter)
5. Processing Pipeline (Velocity analyzer)
6. State Management
7. Tauri Commands
8. Python Emitter
9. Frontend (Three.js)
10. Integration

**What's working:**
- Emitter generates synthetic 3D position data
- Data flows via WebSocket to Tauri app
- Processing pipeline analyzes for velocity anomalies
- 3D visualization shows entity positions in real-time
- Floor planes can be manually added

**Next steps (future work):**
- Sync layer implementation (SQLite backend)
- Additional analyzers (zone, floor transition)
- Marker support
- Improved UI controls
- Database playback source
