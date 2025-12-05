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
