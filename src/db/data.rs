//26.08.2025 by Matteo Fava

use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{Write, stdin, stdout},
    path::{Path, PathBuf},
};

#[derive(Deserialize, Serialize)]
pub struct Config {
    pub auth: Auth,
}

impl Config {
    pub fn from(client_id: u32, client_secret: String) -> Config {
        Config {
            auth: Auth {
                client_id,
                client_secret,
            },
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Auth {
    pub client_id: u32,
    pub client_secret: String,
}

pub fn get_data_dir() -> anyhow::Result<PathBuf> {
    let data_dir = dirs_next::data_dir()
        .ok_or_else(|| anyhow::anyhow!("Error: can't find data directory."))?
        .join("trackmaster");
    fs::create_dir_all(data_dir.join("gpx"))
        .context("Error: can't create gpx directory in trackmaster")?;

    Ok(data_dir)
}

//read input from terminal (NOT DEFINITIVE WAY!!)
fn read_input(msg: &str) -> anyhow::Result<String> {
    print!("\n{} ", msg);
    stdout().flush()?;
    let mut inp = String::new();
    stdin().read_line(&mut inp)?;
    Ok(inp.trim().to_string())
}

//get client id and client secret from user
fn get_client_info() -> anyhow::Result<Config> {
    //ask client id
    let client_id: u32 = read_input("Client id:")?.parse::<u32>()?;
    //ask client secret
    let client_secret: String = read_input("Client secret:")?;
    //Config
    Ok(Config::from(client_id, client_secret))
}

pub fn init_config(config_path: &Path) -> anyhow::Result<()> {
    //create an empty config file if not existent
    //if the file exists, I suppose it's already full and correct
    if !config_path.exists() {
        let config = get_client_info()?;
        let toml_str = toml::to_string_pretty(&config)?;
        let mut file = File::create(config_path)?;
        file.write_all(toml_str.as_bytes())?;
    }
    Ok(())
}
