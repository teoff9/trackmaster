use crate::{
    data::config::{read_config, read_input},
    db::{
        db_structs::Token,
        error::DbError,
        queries::{get_token, save_token},
    },
};
use anyhow::bail;
use reqwest::blocking::{Client, Response};
use std::{collections::HashMap, path::Path};

//get Token from response
fn token_from_resp(resp: Response) -> anyhow::Result<Token> {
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

//obtain a new access token from strava
pub fn obtain_new_token(
    client_id: u32,
    client_secret: String,
    refresh_token: &str,
) -> anyhow::Result<Token> {
    //client
    let client = Client::new();

    //crea hash map
    let params: HashMap<String, String> = HashMap::from([
        ("client_id".into(), client_id.to_string()),
        ("client_secret".into(), client_secret),
        ("grant_type".into(), "refresh_token".into()),
        ("refresh_token".into(), refresh_token.into()),
    ]);

    //invia la risposta
    let resp = client
        .post("https://www.strava.com/oauth/token")
        .form(&params)
        .send()?;

    //check the response code
    token_from_resp(resp)
}

//check if token is valid for at least N seconds
fn is_valid_for(token: &Token, n: i64) -> bool {
    token.expires_at >= chrono::Utc::now().timestamp() + n
}

fn first_auth(client_id: u32, client_secret: String, db_path: &Path) -> anyhow::Result<()> {
    let client = Client::new();
    let oauth_url = format!(
        "https://www.strava.com/oauth/authorize?client_id={}&response_type={}&redirect_uri={}&scope={}",
        client_id, "code", "http://localhost:8888/callback", "activity:read_all"
    );
    open::that(oauth_url)?;
    let code = read_input("Paste code given by strava here:")?;
    let params: HashMap<String, String> = HashMap::from([
        ("client_id".into(), client_id.to_string()),
        ("client_secret".into(), client_secret),
        ("code".into(), code),
        ("grant_type".into(), "authorization_code".into()),
    ]);
    let resp = client
        .post("https://www.strava.com/oauth/token")
        .form(&params)
        .send()?;
    let token = token_from_resp(resp)?;

    save_token(db_path, &token)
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
        Err(DbError::TokenNotFound) => first_auth(c_id, c_secret, db_path),
        Err(e) => Err(anyhow::anyhow!("Database error: {}", e)),
    }
}
