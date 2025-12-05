# Firefighter Tracking App - Design Document

**Date:** 2025-12-04
**Status:** Approved for implementation

## Overview

A firefighter tracking application for R&D and proof-of-concept, with production-quality core components. The system tracks firefighter positions in 3D space, supports collaborative multi-receiver setups, and provides pluggable analysis capabilities.

### Goals

- Track firefighter positions in 3D (x, y, z coordinates)
- Support multiple data sources (synthetic emitter, radio bridges, database)
- Enable collaboration between multiple app instances via shared state
- Provide pluggable processing pipeline for analysis (velocity gates, zones, anomalies)
- Maintain local-first architecture for reliability (works offline)
- Design for Rust migration path (start Python emitter, core in Rust)

### Non-Goals (for initial implementation)

- Production radio bridge integration (placeholder interface only)
- Complex floor plan import (CAD, BIM)
- Mobile-specific UI optimizations

---

## Architecture

```
┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐
│  Python Emitter │  │  Radio Bridge   │  │  DB Source      │
│   (dev only)    │  │  (future)       │  │  (collaborative)│
└────────┬────────┘  └────────┬────────┘  └────────┬────────┘
         │                    │                    │
         └────────────────────┼────────────────────┘
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                    TAURI APPLICATION (Rust)                      │
│                                                                  │
│  Data Ingestion (trait RawDataAdapter)                          │
│       ▼                                                          │
│  Position Completion (trait PositionCompleter)                  │
│       ▼                                                          │
│  Fusion Engine (trait FusionEngine)                             │
│       ▼                                                          │
│  Processing Pipeline (Vec<Box<dyn Analyzer>>)                   │
│       ▼                                                          │
│  State Store + Local SQLite                                     │
│       ▼                                                          │
│  Sync Layer (trait SyncBackend)                                 │
│       ▼                                                          │
│  UI (WebView + Three.js)                                        │
│                                                                  │
└──────────────────────────┬──────────────────────────────────────┘
                           │
                           ▼
                 ┌─────────────────────┐
                 │  Shared SQLite      │  ← Initial R&D
                 │  (PostgreSQL later) │
                 └─────────────────────┘
```

---

## Core Data Model

### Raw Input Data

```rust
/// Raw observation from a receiver before processing
struct RawPositionReport {
    beacon_id: String,
    receiver_id: String,
    receiver_gps: Option<GeoCoordinate>,
    relative_position: Position3D,
    signal_quality: f64,
    timestamp: Timestamp,
}

/// Normalized observation after adapter processing
struct Observation {
    beacon_id: String,
    source_id: String,
    timestamp: Timestamp,
    position: PartialPosition,
    raw_confidence: Option<f64>,
}

enum PartialPosition {
    TwoD { x: f64, y: f64 },
    ThreeD { x: f64, y: f64, z: f64 },
}
```

### Resolved Entities

```rust
/// Fully resolved tracked entity
struct TrackedEntity {
    id: String,
    entity_type: EntityType,
    position: Position3D,
    velocity: Option<Vector3D>,
    timestamp: Timestamp,
    confidence: f64,
    metadata: HashMap<String, Value>,
}

enum EntityType {
    Firefighter { role: Option<String>, team: Option<String> },
    Marker { marker_type: MarkerType },
    Equipment { equipment_type: String },
}

enum MarkerType {
    ReferencePoint,
    BoundaryCorner,
    FloorTransition,
    HazardZone,
    EntryPoint,
    Custom(String),
}

struct Position3D {
    x: f64,
    y: f64,
    z: f64,
    accuracy: Option<f64>,
}
```

### Scene Data (Dynamic)

```rust
/// Floor plan - can start empty, built from markers
struct FloorPlan {
    id: String,
    z_range: (f64, f64),
    boundaries: Vec<Polygon>,
    markers: Vec<MarkerId>,
}

/// Building - grows as floors are defined
struct Building {
    id: String,
    floors: Vec<FloorPlan>,
}
```

---

## Plugin Traits

### Data Ingestion

```rust
/// Converts raw bytes/protocols into normalized observations
trait RawDataAdapter: Send + Sync {
    fn adapt(&self, raw: &[u8]) -> Result<Vec<Observation>, AdapterError>;
    fn capabilities(&self) -> AdapterCapabilities;
}

struct AdapterCapabilities {
    provides_3d: bool,
    provides_velocity: bool,
    confidence_available: bool,
}
```

### Position Completion

```rust
/// Fills in missing dimensions (e.g., infer z from floor context)
trait PositionCompleter: Send + Sync {
    fn complete(&self, obs: &Observation, context: &SceneContext) -> Position3D;
}
```

### Fusion

```rust
/// Combines observations from multiple sources
trait FusionEngine: Send + Sync {
    fn fuse(&self, observations: &[Observation], prior: &PriorState) -> FusedState;
}
```

### Analysis

```rust
/// Pluggable analyzer for processing pipeline
trait Analyzer: Send + Sync {
    fn id(&self) -> &str;
    fn analyze(&self, state: &FusedState, history: &StateHistory) -> Vec<AnalyzerOutput>;
    fn config_schema(&self) -> ConfigSchema;
}

enum AnalyzerOutput {
    Alert { severity: Severity, entity_id: String, message: String, expires: Option<Timestamp> },
    Annotation { entity_id: String, key: String, value: Value },
    ZoneEvent { entity_id: String, zone_id: String, event_type: ZoneEventType },
}
```

**Built-in analyzers:**
- `VelocityAnalyzer` - detect sudden stops, falls, unusual movement
- `ZoneAnalyzer` - geofencing, enter/exit events
- `FloorTransitionAnalyzer` - vertical movement, possible falls

### Sync

```rust
/// Backend for collaborative sync
trait SyncBackend: Send + Sync {
    fn publish(&self, observations: &[Observation]) -> Result<(), SyncError>;
    fn subscribe(&self, callback: Box<dyn Fn(Vec<Observation>) + Send>);
    fn publish_scene_update(&self, update: SceneUpdate) -> Result<(), SyncError>;
    fn status(&self) -> ConnectionStatus;
}

enum ConnectionStatus {
    Connected { peers: usize, latency_ms: u32 },
    Degraded { reason: String },
    Offline,
}
```

**Initial implementation:** `SqliteSyncBackend` using a separate SQLite file as "remote"

---

## Local-First Architecture

Each Tauri app maintains its own local SQLite database:

```
local.sqlite
├── local_observations    (everything received directly)
├── local_scene           (floors, markers, entity metadata)
├── sync_queue            (outbound pending if offline)
└── sync_state            (tracking what's synced)
```

**Guarantees:**
- App works fully offline
- No data loss if network fails
- Local DB is complete record of direct observations
- Sync catches up when connectivity restored
- Conflict resolution: last-write-wins (simple, sufficient for use case)

---

## UI Design

### Cold Start (Primary)

3D viewport showing positions as point cloud:
- No floor data initially
- User rotates/pans to match physical view of building
- Can manually add floor planes at z-heights
- Markers define structure over time

### After Floors Defined

- 3D view remains available
- 2D floor-by-floor view unlocks
- Floor selector tabs
- Entity list with floor assignments

### Components

- **3D Viewport:** Three.js, orbit controls, preset camera angles
- **Entity List:** Current positions, status, alerts
- **Alert Panel:** Recent events, acknowledgment
- **Floor Controls:** Add/edit floor planes, select active floor
- **Connection Status:** Sync state indicator

### Tech Stack

- Rust backend owns all state
- Tauri commands for frontend queries/actions
- Tauri events push state updates to frontend
- Minimal JS - just renders what Rust tells it
- Three.js for 3D rendering
- Simple HTML/CSS for panels (or lightweight framework like Preact)

---

## Python Emitter (Dev Tool)

Standalone Python application for generating synthetic tracking data.

```python
# Configuration
BuildingConfig:
    floors: int
    floor_height: float
    footprint: (width, depth)
    complexity: "box" | "l_shape" | "complex"

# Entity behaviors
- RandomWalk
- PatrolRoute
- SearchPattern
- Stationary (test alerts)
- FallEvent (test vertical alerts)

# Transports
- WebSocketTransport
- DatabaseTransport (write to shared.sqlite)
- FileTransport (for replay)

# CLI
uv run emitter --floors 3 --entities 6 --behavior search --transport ws://localhost:8080
```

---

## Coordinate System & Anchoring

**Initial approach (R&D):** Receiver-relative positioning
- Positions relative to primary receiver
- GPS provides rough absolute reference
- Sufficient for relative firefighter positions

**Future enhancements (pluggable via CoordinateResolver trait):**
- Marker-assisted anchoring
- Multi-receiver fusion for improved GPS
- Building-anchored coordinates
- Collaborative voting on positions

---

## Data Flow Summary

```
1. Raw data arrives (emitter, radio bridge, database)
2. RawDataAdapter normalizes to Observation
3. PositionCompleter fills missing dimensions
4. FusionEngine combines multi-source observations
5. Processing pipeline runs analyzers
6. State store updated, alerts emitted
7. UI receives state update, re-renders
8. Sync layer publishes to shared DB (background, non-blocking)
```

---

## Technology Choices

| Component | Technology | Rationale |
|-----------|------------|-----------|
| Core application | Rust + Tauri | Cross-platform native, performance, safety |
| Local database | SQLite | Embedded, reliable, easy backup |
| Shared database (R&D) | SQLite | Simple, no infrastructure |
| Shared database (prod) | PostgreSQL | Scalable, real remote |
| 3D rendering | Three.js | Standard, well-documented |
| Frontend | Minimal JS/Preact | Keep logic in Rust |
| Emitter | Python + uv | Rapid iteration, dev-only tool |
| IPC | WebSocket (initial) | Simple, swappable later |

---

## Open Questions / Future Work

1. **Radio bridge protocol** - TBD based on hardware selection
2. **Floor inference from movement** - Future analyzer plugin
3. **Marker semantic UI** - How users assign meaning to markers
4. **Multi-building support** - Single incident, multiple structures
5. **Historical playback controls** - Scrub through past incidents

---

## Success Criteria

1. Emitter generates realistic synthetic data
2. Tauri app displays 3D positions in real-time
3. Multiple app instances sync via shared SQLite
4. At least one analyzer (velocity) produces alerts
5. App works offline, syncs when reconnected
6. Floor planes can be manually defined and visualized
