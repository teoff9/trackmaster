//26.08.2025 by Matteo Fava

use crate::db::{
    data::read_config,
    error::DbError,
    queries::{Token, get_token, save_token},
};
use anyhow::bail;
use reqwest::blocking::Client;
use std::{collections::HashMap, path::Path};

//obtain a new access token from strava
pub fn obtain_new_token(
    client_id: u32,
    client_secret: String,
    refresh_token: &str,
) -> anyhow::Result<Token> {
    //client
    let client = Client::new();

    //crea hash map
    let params = HashMap::from([
        ("client_id".to_string(), client_id.to_string()),
        ("client_secret".to_string(), client_secret),
        ("grant_type".to_string(), "refresh_token".to_string()),
        ("refresh_token".to_string(), refresh_token.to_string()),
    ]);

    //invia la risposta
    let resp = client
        .post("https://www.strava.com/oauth/token")
        .form(&params)
        .send()?;

    //check the response code
    match resp.status().as_u16() {
        200 => {
            let token = resp.json()?;
            Ok(token)
        }
        400 => bail!("Error: bad request to strava api."),
        401 => bail!("Error: unauthorized request."),
        403 => bail!("Error: forbidden request."),
        429 => bail!("Error: too many requests."),
        _ => bail!(format!(
            "Errro: api internal server error {}",
            resp.status().as_u16()
        )),
    }
}

//check if token is valid for at least N seconds
fn is_valid_for(token: &Token, n: i64) -> bool {
    token.expires_at >= chrono::Utc::now().timestamp() + n
}

//authenticate with strava
pub fn auth(db_path: &Path, config_path: &Path) -> anyhow::Result<()> {
    //get the client id and secret from config.toml
    let (c_id, c_secret) = read_config(config_path)?;

    //get the token from database and check weather is still usable
    //otherwise get a new token and save it
    match get_token(db_path) {
        Ok(token) => {
            //controlla se e' ancora valido per almeno mezz'ora
            if !is_valid_for(&token, 1800) {
                //ottieni un nuovo token
                let new_token = obtain_new_token(c_id, c_secret, &token.refresh_token)?;
                save_token(db_path, &new_token)
            } else {
                Ok(())
            }
        }
        Err(DbError::TokenNotFound) => todo!(),
        Err(e) => Err(anyhow::anyhow!("Database error: {}", e)),
    }
}
