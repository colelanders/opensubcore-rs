use opensubcore_rs::core::auth;
use opensubcore_rs::opts;

#[tokio::main]
async fn main() -> Result<(), opts::Error> {
    let mut args = opts::Args::from_env();
    let server: Option<String> = args.opt("-s", "--server")?;
    let username: Option<String> = args.opt("-u", "--user")?;
    let password: Option<String> = args.opt("-p", "--password")?;
    auth::authenticate(server.unwrap(), username.unwrap(), password.unwrap())
        .await
        .expect("authenticated");

    Ok(())
}
