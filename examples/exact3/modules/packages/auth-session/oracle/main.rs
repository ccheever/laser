use exact_pkg_auth_session::*;
fn main() {
    println!("{}", serde_json::to_string(&schema()).unwrap());
    for host in ["127.0.0.1", "[::1]", "localhost", "other"] {
        for port in ["0", "54321", "65535", "65536", "-1", "+80", "", "a"] {
            let cb = format!("http://{host}:{port}/auth/cb");
            let grant = format!("http://{host}/auth/cb");
            println!(
                "au_grant(callback: b{cb:?},grant: b{grant:?})=={}",
                callback_matches_grant(&cb, &grant)
            );
        }
    }
}
