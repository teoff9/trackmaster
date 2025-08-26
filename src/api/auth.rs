//26.08.2025 by Matteo Fava

use std::path::Path;

use crate::db::queries::get_token;

pub fn auth(db_path: &Path) -> anyhow::Result<()> {
    let token = get_token(db_path);
}

pub fn go_to_auth() -> anyhow::Result<()> {
    todo!()
}
