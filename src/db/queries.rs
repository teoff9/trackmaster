//26.08.2025 by Matteo Fava

use crate::db::error::DbError;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::Path;

//try to connect to db
pub fn connection(db_path: &Path) -> anyhow::Result<Connection, DbError> {
    Connection::open(db_path).map_err(|_| DbError::ConnectionError(db_path.display().to_string()))
}

//init the db (create tables if not existent)
pub fn init_db(db_path: &Path) -> anyhow::Result<()> {
    //connection
    let conn = connection(db_path)?;

    //tokens tables
    conn.execute(
        "CREATE TABLE IF NOT EXISTS token (
                    access_token TEXT NOT NULL,
                    refresh_token TEXT NOT NULL,
                    expires_at INTEGER NOT NULL     -- UNIX timestamp
                    )",
        [],
    )
    .map_err(|e| DbError::Sqlite(e))?;

    //activity table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS activity (
            id INTEGER PRIMARY KEY,           -- ID attività Strava
            name TEXT NOT NULL,               -- Nome attività
            description TEXT,                 -- Descrizione opzionale
            gpx_file TEXT,                    -- Path al file GPX locale
            distance REAL,                    -- Distanza in metri
            total_elevation_gain REAL,        -- Dislivello positivo (m)
            sport_type TEXT NOT NULL,         -- Tipo attività (es. Run, Ride, TrailRun...)
            start_date TEXT NOT NULL,         -- Data/ora ISO8601 (stringa)
            elapsed_time INTEGER NOT NULL,    -- Durata totale (s)
            moving_time INTEGER NOT NULL      -- Durata in movimento (s)
            )",
        [],
    )
    .map_err(|e| DbError::Sqlite(e))?;

    Ok(())
}

//Token structure
#[derive(Debug, Deserialize, Serialize)]
pub struct Token {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
}

//get the token from db
pub fn get_token(db_path: &Path) -> anyhow::Result<Token, DbError> {
    let conn = connection(db_path)?;

    let mut stmt = conn
        .prepare("SELECT access_token, refresh_token, expires_at FROM token LIMIT 1")
        .map_err(|_| DbError::PrepareError("query to access token".into()))?;

    match stmt.query_row([], |r| {
        Ok(Token {
            access_token: r.get(0)?,
            refresh_token: r.get(1)?,
            expires_at: r.get(2)?,
        })
    }) {
        Ok(t) => Ok(t),
        Err(rusqlite::Error::QueryReturnedNoRows) => Err(DbError::TokenNotFound),
        Err(e) => Err(DbError::Sqlite(e)),
    }
}

//save the token
pub fn save_token(db_path: &Path, new_token: &Token) -> anyhow::Result<()> {
    let conn = connection(db_path)?;

    conn.execute(
        "INSERT OR REPLACE INTO token (rowid, access_token, refresh_token, expires_at)
         VALUES (1, ?1, ?2, ?3)",
        rusqlite::params![
            new_token.access_token,
            new_token.refresh_token,
            new_token.expires_at
        ],
    )?;

    Ok(())
}
