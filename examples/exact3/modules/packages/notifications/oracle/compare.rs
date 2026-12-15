use exact_pkg_notifications as port;
use rust_ref as stock;
use serde_json::json;

fn main() {
    let mut seed = 0x9355244_u64;
    let mut n = 0;
    let mut good = 0;
    let schemes = vec!["https".into(), "exact-notes".into()];
    let hosts = vec!["notes.example".into(), "::1".into()];
    for i in 0..1_000_000 {
        let mut pick = |parts: &[&str]| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            parts[((seed >> 32) as usize) % parts.len()].to_owned()
        };
        let scheme = pick(&[
            "https",
            "HTTPS",
            "exact-notes",
            "http",
            "file",
            "javascript",
            "data",
            "VBscript",
            "😺",
            "",
        ]);
        let host = pick(&[
            "notes.example",
            "NOTES.example",
            "[::1]",
            "[::1",
            "[]",
            "[::1]tail",
            "user@host",
            "e.x",
            "",
            ":",
            "雪",
        ]);
        let port = pick(&[
            "", "", ":0", ":65535", ":65536", ":01", ":+1", ":", ":1:2", ":-1",
        ]);
        let seg = pick(&[
            "", "notes", "%2E%2e", "%2f", "%5C", "%+A", "./x", "%", "%ff", "%2", "%00", "%C2%A0",
            "λ", "\\", "a b", "..", "\x7f",
        ]);
        let suffix = pick(&["", "#../", "?x=//", "/x", "/../", "\n", "?%3d"]);
        let mut raw = format!("{scheme}://{host}{port}/{seg}/{i}{suffix}");
        match i % 13 {
            0 => raw = format!(" https://notes.example/{i} \n"),
            1 => raw = format!("https://[::1]:65535/{seg}?{i}"),
            2 => raw = format!("https://notes.example/%{:02X}/{i}", (i / 13) % 256),
            3 => {
                raw = format!(
                    "https://notes.example/{}/{i}",
                    char::from_u32((i / 13) % 256).unwrap()
                )
            }
            4 => raw = format!("https://notes.example/{seg}{suffix}"),
            5 => raw = format!("exact-notes://{host}{port}/{i}"),
            6 if i % 101 == 0 => raw = format!("https://a/{}", "x".repeat(2037 + (i as usize % 3))),
            _ => {}
        }
        let allowed = if i % 4 == 0 { &hosts[..0] } else { &hosts[..] };
        let a =
            stock::native::validate_tap_url(&raw, &schemes, allowed).map_err(|x| format!("{x:?}"));
        let b =
            port::native::validate_tap_url(&raw, &schemes, allowed).map_err(|x| format!("{x:?}"));
        assert_eq!(a, b, "i={i} {raw:?} {allowed:?}");
        good += usize::from(a.is_ok());
        let data = json!({"a":[i,null,false,{"x":seg}],"t":suffix});
        macro_rules! item {
            ($m:ident) => {{
                $m::action_stream_item(&$m::NotificationActionEvent {
                    notification_id: format!("id-{i}"),
                    action_id: format!("{}\n\u{0}{}", scheme, seg),
                    foreground: i % 2 == 0,
                    navigate: (i % 3 != 0).then(|| raw.clone()),
                    data: data.clone(),
                })
            }};
        }
        assert_eq!(item!(stock), item!(port), "i={i} {raw:?} {data}");
        n += 1;
    }
    assert!(good > 0 && good < n);
    println!("{}", json!({"validate_tap_url":n,"action_stream_item":n}));
}
