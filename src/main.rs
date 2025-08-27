//26.08.2025 by Matteo Fava
// Main file for trackmaster

use trackmaster::{
    api::auth::{auth, obtain_new_token},
    db::{
        data::{get_data_dir, init_config},
        queries::init_db,
    },
};

fn main() -> anyhow::Result<()> {
    // 1. setup dirs, config.toml and db
    let data_dir = get_data_dir()?;
    let db_path = data_dir.join("trackmaster.db");
    let config_path = data_dir.join("config.toml");
    init_db(&db_path)?;
    init_config(&config_path)?;

    dbg!(data_dir);

    // 2. auth
    auth(&db_path, &config_path)?;

    Ok(())
}
