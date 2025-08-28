//26.08.2025 by Matteo Fava

use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{Write, stdin, stdout},
    path::{Path, PathBuf},
};

//Config file structure
#[derive(Deserialize, Serialize)]
struct Config {
    auth: Auth,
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

//Auth for Config file structure
#[derive(Serialize, Deserialize)]
struct Auth {
    client_id: u32,
    client_secret: String,
}

//get data directory, create it if not present
pub fn get_data_dir() -> anyhow::Result<PathBuf> {
    let data_dir = dirs_next::data_dir()
        .ok_or_else(|| anyhow::anyhow!("Error: can't find data directory."))?
        .join("trackmaster");
    fs::create_dir_all(data_dir.join("gpx"))?;

    Ok(data_dir)
}

//read input from terminal (NOT DEFINITIVE WAY!!)
pub fn read_input(msg: &str) -> anyhow::Result<String> {
    print!("\n{} ", msg);
    stdout().flush()?;
    let mut inp = String::new();
    stdin().read_line(&mut inp)?;
    Ok(inp.trim().to_string())
}

//get client id and client secret from user
fn get_client_info() -> anyhow::Result<Config> {
    let client_id: u32 = read_input("Client id:")?.parse::<u32>()?; //ask client id
    let client_secret: String = read_input("Client secret:")?; //ask client secret

    Ok(Config::from(client_id, client_secret))
}

//init the config file
pub fn init_config(config_path: &Path) -> anyhow::Result<()> {
    //create an empty config file if not existent
    //if the file exists, I suppose it's already correct
    if !config_path.exists() {
        let config = get_client_info()?;
        let toml_str = toml::to_string_pretty(&config)?;
        let mut file = File::create(config_path)?;
        file.write_all(toml_str.as_bytes())?;
    }
    Ok(())
}

//load config auth data
pub fn read_config(config_path: &Path) -> anyhow::Result<(u32, String)> {
    let file = fs::read_to_string(config_path)?;
    let config: Config = toml::from_str(&file)?;
    Ok((config.auth.client_id, config.auth.client_secret))
}
