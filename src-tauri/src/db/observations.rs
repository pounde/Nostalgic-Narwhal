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
