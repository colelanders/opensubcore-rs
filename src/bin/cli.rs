use opensubcore_rs::core::auth;

fn main() {
    let server = "".to_string();
    let username = "".to_string();
    let password = "".to_string();
    auth::authenticate(server, username, password).expect("authenticated");
}
