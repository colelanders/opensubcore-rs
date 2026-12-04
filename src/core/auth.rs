use std::error::Error;

use rand::{RngExt, distr::Alphanumeric};
use reqwest::Client;

use crate::core::subsonic::response::Envelope;

const APP_NAME: &str = "opensubcore-rs";

pub async fn authenticate(
    server: String,
    username: String,
    password: String,
) -> Result<(), Box<dyn Error>> {
    if !server.is_empty() && !username.is_empty() && !password.is_empty() {
        let salt = salt_gen();
        // MD5 is considered outdated and cryptographically broken
        // https://www.kb.cert.org/vuls/id/836068
        let digest = md5::compute(format!("{}{}", password, salt).as_bytes());
        let client = Client::new();
        let body = client
            .get(format!("{}/rest/ping.view", server))
            .query(&[
                ("u", username),
                ("t", format!("{:x}", digest)),
                ("s", salt),
                ("v", "1.16.1".into()),
                ("c", APP_NAME.into()),
            ])
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;

        let env: Envelope = quick_xml::de::from_str(&body)?;
        env.into_result()?;

        Ok(())
    } else {
        Err("failed authentication".into())
    }
}

fn salt_gen() -> String {
    rand::rng()
        .sample_iter(&Alphanumeric)
        .take(6)
        .map(char::from)
        .collect()
}
