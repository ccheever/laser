use exact_pkg_notifications::{native::*, *};
mod emit;
use emit::*;
fn url(raw: &str, schemes: &[String], hosts: &[String]) {
    let pack = |items: &[String]| {
        let mut v = vec![];
        for s in items {
            field(&mut v, s)
        }
        lit(v)
    };
    let r = match validate_tap_url(raw, schemes, hosts) {
        Ok(t) => format!("Y{t}"),
        Err(NotificationError::InvalidTapUrl(msg)) => format!("N{msg}"),
        _ => unreachable!(),
    };
    emit(
        "url",
        format!(
            "nt_validate_tap_url(raw: {}, schemes: {}, hosts: {}, edit dst: dst.as_mut_slice())",
            lit(raw),
            pack(schemes),
            pack(hosts)
        ),
        r,
    );
}
fn main() {
    let schemes = ["https".to_string(), "exact-notes".to_string()];
    let hosts = ["notes.example".to_string(), "[::1]".to_string()];
    let tests = include_str!("../src/tests.rs");
    for line in tests.lines() {
        if let Some(raw) = line
            .trim()
            .strip_prefix('"')
            .and_then(|l| l.strip_suffix("\","))
        {
            if raw.contains("://") || raw == "javascript:alert(1)" || raw == "not-a-url" {
                url(&raw.replace("\\\\", "\\"), &schemes, &hosts)
            }
        }
    }
    for s in [
        "",
        "https://",
        "https://[]",
        "https://[a]!",
        "https://a:b:c",
        "https://a:65536",
        "https://a:65535/ok",
        "https://a/%FF",
        "https://a/%",
        "https://a/%xx",
        "https://a/%2f",
        "https://a/%5c",
        "https://a/%2E.",
        "https://a/?x=../",
        "https://a/λ",
        " ftp://a",
        "data://a",
        "vBsCript://a",
        "javascript://a",
        "\u{3000}HTTPS://NOTES.EXAMPLE/n/42\n",
        "https://[::1]:8443/notes/1",
        "https://[::1]/notes/1",
    ] {
        url(s, &schemes, &[])
    }
    for s in [
        "https://notes.example/n/1",
        "https://notes.example/n/42",
        "exact-notes://notes.example/inbox",
        "https://attacker.example/steal",
        "https://[::1]/x",
    ] {
        url(s, &schemes, &hosts)
    }
    for n in [2048, 2049] {
        url(&format!("https://a/{}", "a".repeat(n - 10)), &schemes, &[])
    }
    let mut seed = 1789u32;
    for _ in 0..6 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        url(
            &format!("https://notes.example/%{:02X}", seed % 256),
            &schemes,
            &hosts,
        );
    }
    emit(
        "schema",
        "nt_schema(edit dst: dst.as_mut_slice())".into(),
        serde_json::to_vec(&schema()).unwrap(),
    );
}
