pub mod queries;
pub mod schema;

use rusqlite::Connection;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct DbConn(pub Mutex<Connection>);

impl DbConn {
    pub fn new(app_data_dir: &PathBuf) -> Result<Self, String> {
        fs::create_dir_all(app_data_dir).map_err(|e| format!("Failed to create data dir: {}", e))?;

        let db_path = app_data_dir.join("data.db");
        let conn = Connection::open(&db_path).map_err(|e| format!("Failed to open database: {}", e))?;

        // Enable WAL mode for better concurrency
        conn.execute_batch("PRAGMA journal_mode=WAL;")
            .map_err(|e| format!("Failed to set WAL mode: {}", e))?;

        // Enable foreign keys
        conn.execute_batch("PRAGMA foreign_keys=ON;")
            .map_err(|e| format!("Failed to enable foreign keys: {}", e))?;

        // Create tables
        conn.execute_batch(schema::CREATE_TABLES)
            .map_err(|e| format!("Failed to create tables: {}", e))?;

        // Seed default user
        conn.execute_batch(schema::SEED_DEFAULT_USER)
            .map_err(|e| format!("Failed to seed default user: {}", e))?;

        Ok(DbConn(Mutex::new(conn)))
    }
}
