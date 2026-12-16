use exact_apple_tool::{build::product_directory, root};
use std::{env, ffi::OsStr, os::unix::ffi::OsStrExt};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn case(name: &str, names: &[u8], private: Option<&[u8]>) {
    env::set_var("EXACT_HOURLY_SHARED_PRODUCTS", OsStr::from_bytes(names));
    match private {
        Some(path) => env::set_var("EXACT_HOURLY_PRODUCTS", OsStr::from_bytes(path)),
        None => env::remove_var("EXACT_HOURLY_PRODUCTS"),
    }
    let result = product_directory(name);
    let raw = result.as_os_str().as_bytes();
    let answer = match raw.strip_prefix(root().as_os_str().as_bytes()) {
        Some(rest) => [b"/root", rest].concat(),
        None => raw.to_owned(),
    };
    println!(
        "{}\t{}\t{}\t{}\t{}",
        hex(name.as_bytes()),
        hex(names),
        hex(private.unwrap_or_default()),
        hex(&answer),
        u8::from(private.is_some())
    );
}

fn main() {
    // Use a fixed pid in the two format strings harvested from edits.rs.
    let edits = include_str!(concat!(
        env!("RUST_TREE"),
        "/apple/tool/tests/origin/edits.rs"
    ));
    for line in edits
        .lines()
        .map(str::trim)
        .filter(|s| s.starts_with("\"origin-") && s.ends_with("-{}\","))
    {
        let name = line
            .trim_end_matches(',')
            .trim_matches('"')
            .replace("{}", "193");
        case(&name, b"", None);
        case(&name, b"", Some(b"/jobs/"));
        case(
            &name,
            format!("a\ttarget/skelios/{name}\u{2003}b").as_bytes(),
            Some(b"/p"),
        );
    }
    for name in [
        "",
        "x",
        "/x",
        "..",
        "a b",
        "λ",
        "test/",
        "./a/b",
        "compile-only",
    ] {
        let shared = format!("target/skelios/{name}");
        for names in [
            shared.as_bytes(),
            format!("{shared}!").as_bytes(),
            format!("!{shared}").as_bytes(),
            &[shared.as_bytes(), b" \xff"].concat(),
            format!("\u{a0}{shared}\n").as_bytes(),
            b"",
        ] {
            case(name, names, Some(b"\xf7tmp"));
        }
        case(name, b"", Some(b""));
        case(name, b"", None);
    }
    let mut seed = 0x217516u32;
    for i in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let name = format!("app-{seed:x}");
        let sep = [
            " ", "\t", "\n", "\u{0085}", "\u{202f}", "\u{3000}", "\u{200b}", "",
        ][i % 8];
        case(
            &name,
            format!("x{sep}target/skelios/{name}{sep}y").as_bytes(),
            Some(b"/work/"),
        );
    }
}
