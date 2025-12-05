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
