//27.08.2025 by Matteo Fava

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("No token found in database")]
    TokenNotFound,

    #[error("Failed to connect to database at {0}")]
    ConnectionError(String),

    #[error("Failed to prepare SQL statement: {0}")]
    PrepareError(String),

    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("Other error: {0}")]
    Other(#[from] anyhow::Error),
}
