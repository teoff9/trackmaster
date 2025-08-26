//26.08.2025 by Matteo Fava
// Main file for trackmaster

use trackmaster::{
    api::auth::auth,
    db::{data::get_data_dir, queries::init_db},
};

fn main() -> anyhow::Result<()> {
    // 1. setup dirs and db
    let data_dir = get_data_dir()?;
    let db_path = data_dir.join("trackmaster.db");
    init_db(&db_path)?;

    dbg!(data_dir);

    // 2. auth
    auth(&db_path)?;

    Ok(())
}
