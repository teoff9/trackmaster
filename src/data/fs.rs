use std::{fs, path::PathBuf};

//get data directory, create it if not present
pub fn get_data_dir() -> anyhow::Result<PathBuf> {
    let data_dir = dirs_next::data_dir()
        .ok_or_else(|| anyhow::anyhow!("Error: can't find data directory."))?
        .join("trackmaster");
    fs::create_dir_all(data_dir.join("gpx"))?;

    Ok(data_dir)
}
