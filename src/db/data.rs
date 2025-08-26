//26.08.2025 by Matteo Fava

use anyhow::Context;
use std::{fs, path::PathBuf};

pub fn get_data_dir() -> anyhow::Result<PathBuf> {
    let data_dir = dirs_next::data_dir()
        .ok_or_else(|| anyhow::anyhow!("Error: can't find data directory."))?
        .join("trackmaster");
    fs::create_dir_all(data_dir.join("gpx"))
        .context("Error: can't create gpx directory in trackmaster")?;

    Ok(data_dir)
}
