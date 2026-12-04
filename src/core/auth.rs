use std::error::Error;

pub fn authenticate(
    server: String,
    username: String,
    password: String,
) -> Result<(), Box<dyn Error>> {
    // Parameters (MUST be URLEncoded, see https://www.w3schools.com/tags/ref_urlencode.asp)
    // u -> username
    // t -> token computed as md5(password + salt)
    // s -> salt used to compute t (a random string called the salt, of at least six characters)
    // v -> protocol version
    // c -> unique string identifing the client
    if !server.is_empty() && !username.is_empty() && !password.is_empty() {
        Ok(())
    } else {
        Err("failed authentication".into())
    }
}
