//26.08.2025 by Matteo Fava

use anyhow::Context;
use rusqlite::Connection;
use std::path::Path;

pub fn init_db(db_path: &Path) -> anyhow::Result<()> {
    //apri o crea il db
    let conn = Connection::open(db_path).context(format!(
        "Error: impossible to create or open database at {:?}.",
        db_path
    ))?;

    //access and refresh tokens
    conn.execute(
        "CREATE TABLE IF NOT EXISTS token (
                    access_token TEXT NOT NULL,
                    refresh_token TEXT NOT NULL,
                    expires_at INTEGER NOT NULL     -- UNIX timestamp
                    )",
        [],
    )
    .context("Error: impossible to create tokens table")?;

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
    .context("Error: impossible to create activity table")?;

    Ok(())
}

pub struct Token {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
}

pub fn get_token(db_path: &Path) -> anyhow::Result<Token> {
    let conn = Connection::open(db_path).context(format!(
        "Error: impossible to create or open database at {:?}.",
        db_path
    ))?;

    let mut stmt = conn
        .prepare("SELECT access_token, refresh_token, expires_at FROM token LIMIT 1")
        .context("Error: impossible to prepare statement for token")?;

    let token = stmt.query_row([], |r| {
        Ok(Token {
            access_token: r.get(0)?,
            refresh_token: r.get(1)?,
            expires_at: r.get(2)?,
        })
    });

    //in case there isn't yet a token
    match token {
        Ok(t) => Ok(t),
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            anyhow::bail!("No token found in db.")
        }
        Err(e) => Err(e).context("Error: error querying from database."),
    }
}
