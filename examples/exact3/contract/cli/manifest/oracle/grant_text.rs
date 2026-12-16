use contract::{CompileError, Manifest};
use std::hint::black_box;

fn error(id: &str, message: &str) -> CompileError {
    CompileError {
        pass: "app",
        id: id.into(),
        message: message.into(),
        span: Default::default(),
        file: None,
        related: Box::new([]),
    }
}

fn main() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/account");
    let mut auth = Manifest::read(&path).unwrap().auth().unwrap().unwrap();
    let mut seed = 8143u32;
    for name in [
        auth.secret.clone(),
        "".into(),
        "ß".into(),
        "a b".into(),
        "a".repeat(64),
    ] {
        auth.secret = name;
        println!("0\t{}\t{}", auth.secret, auth.secret_grant());
    }
    let id = "app-auth-required";
    for key in [
        id,
        "",
        "app-auth-require",
        "app-auth-required!",
        "app-auth-requireX",
    ] {
        for msg in [
            "",
            "for ",
            " for ",
            " for x",
            " for y for z",
            "β for α",
            " for a for",
            "Add an `auth` block to app.json with `kind: oauth2-pkce` for `exactAccount`",
        ] {
            let e = error(key, msg);
            let pos = e
                .auth_required_construct()
                .map_or(-1, |s| (msg.len() - s.len()) as i64);
            println!("1\t{key}\t{msg}\t{pos}");
        }
    }
    for _ in 0..10 {
        seed = black_box(seed.wrapping_mul(1664525).wrapping_add(1013904223));
        let msg = "foo for ".repeat((seed % 7) as usize) + "foo";
        let e = error(id, &msg);
        let pos = e
            .auth_required_construct()
            .map_or(-1, |s| (msg.len() - s.len()) as i64);
        println!("1\t{id}\t{msg}\t{pos}");
    }
}
