use super::{ffi, rust};
use serde_json::Value;
use std::path::Path;

fn reference(stream: &[u8]) -> Option<String> {
    stream
        .split(|&x| x == 10)
        .filter_map(|s| serde_json::from_slice::<Value>(s).ok())
        .filter(|row| {
            row["reason"] == "compiler-artifact" && row["target"]["name"] == "exact_apple_delivery"
        })
        .find_map(|row| {
            row["filenames"]
                .as_array()?
                .iter()
                .filter_map(Value::as_str)
                .find(|name| Path::new(name).extension().is_some_and(|e| e == "a"))
                .map(str::to_owned)
        })
}

pub fn run() {
    let root = std::env::var_os("RUST_TREE").unwrap();
    let template =
        std::fs::read_to_string(Path::new(&root).join("apple/auth/swift/Hooks.swift")).unwrap();
    let mut state = 0xd311_1172u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let mut dst = vec![0; 16384];
    let mut scratch = vec![0; 16384];
    let mut count = 0;
    let limit = std::env::args()
        .nth(2)
        .map(|s| s.parse().unwrap())
        .unwrap_or(1_000_000u32);
    for i in 0..limit {
        let r = next();
        let ch = char::from_u32(next() % 0x110000).unwrap_or('x');
        let code = char::from_u32(i % 256).unwrap();
        let text = format!("{ch}{code}{r:x}");
        super::recipes::compare(r, &text, &mut dst);
        let name = match r % 8 {
            0 => "app.ibc",
            1 => "launch.exls",
            2 => "",
            3 => "é\n\t",
            _ => &text,
        };
        let msg = &r.to_le_bytes();
        let n = ffi::at_delivery_record(
            true,
            true,
            true,
            name.as_bytes(),
            msg,
            b"",
            text.as_bytes(),
            &mut dst,
        )
        .unwrap();
        assert_eq!(
            &dst[..n as usize],
            rust(name, msg, b"", text.as_bytes()),
            "record {i} {name:?}"
        );
        let hook = template.replace("\"com.example.app:/oauth\"", &format!("{text:?}"));
        let n = ffi::at_auth_hooks(text.as_bytes(), &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], hook.as_bytes(), "hooks {i} {text:?}");
        let arg = match r % 13 {
            0 => ".a",
            1 => "..a",
            2 => "dir/.a",
            3 => "é.a/.",
            4 => "foo.a/..",
            5 => "x.a/",
            6 => "./",
            7 => "file.A",
            8 => "a\\u002ea",
            9 => "",
            _ => "app.a",
        };
        let value = serde_json::to_string(&text).unwrap();
        let filenames = format!(r#"[1,{{"unused":[true,null]}},{value},"{arg}","backup.a"]"#);
        let prefix = match (r >> 8) % 6 {
            0 => r#""reason":false,"#,
            1 => r#""target":{"name":"wrong"},"#,
            2 => r#""filenames":["old.a"],"#,
            3 => r#""unused":[[1]],"#,
            _ => "",
        };
        let mut row=format!(r#"{{{prefix}"target":{{"name":"exact_apple_delivery"}},"reason":"compiler-artifact","filenames":{filenames}}}"#).into_bytes();
        let pos = next() as usize % row.len();
        match (r >> 6) % 11 {
            0 => row[pos] = i as u8,
            1 => {
                row.remove(pos);
            }
            2 => row.insert(pos, 10),
            3 => row.extend_from_slice(b" trailing"),
            4 => row.extend_from_slice(br#", "x":}"#),
            5 => row
                .splice(0..0, b"broken\r\n{}\n".iter().copied())
                .for_each(drop),
            6 => {
                row.pop();
                row.extend_from_slice(br#","target":false}"#);
            }
            7 => {
                row.pop();
                row.extend_from_slice(br#","filenames":[null]}"#);
            }
            8 => {
                row.pop();
                row.extend_from_slice(br#","reason":null}"#);
            }
            9 => row.truncate(pos),
            _ => {}
        }
        let want = reference(&row).unwrap_or_default();
        let n =
            ffi::at_distribution_artifact(&row, b"exact_apple_delivery", &mut scratch, &mut dst)
                .unwrap();
        assert_eq!(&dst[..n as usize], want.as_bytes(), "artifact {i} {row:?}");
        count += 1;
    }
    println!(
        "{}",
        serde_json::json!({"seed":"d3111172","asset_maps":count,"hooks":count,"cargo_streams":count,"recipes":count,"links":count})
    );
}
