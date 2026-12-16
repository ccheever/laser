// Adapted from the ordering group's launch oracle.
use exact_apple_tool::{Failure, Result};
use serde_json::{json, Value};
use std::fmt::Write;

fn lit(data: &[u8]) -> String {
    let mut s = String::from("b\"");
    for &b in data {
        match b {
            b'"' => s.push_str("\\\""),
            b'\\' => s.push_str("\\\\"),
            b'\n' => s.push_str("\\n"),
            32..=126 => s.push(b as char),
            _ => write!(s, "\\x{b:02x}").unwrap(),
        }
    }
    s.push('"');
    s
}

fn case(out: &mut String, name: &str, call: String) {
    writeln!(out, "pub fn test_{name}() -> bool:\n\treturn {call}").unwrap();
}

fn manifest_cases(out: &mut String) {
    let invalid =
        json!({"app":{"id":"org.exact.invalid","name":"Invalid"},"apple":{"launchLink":"false"}});
    let mut values = vec![
        json!({}),
        json!({"apple":{}}),
        json!({"apple":{"launchLink":true}}),
        json!({"apple":{"launchLink":false}}),
    ];
    for v in [json!(null), json!("false"), json!(0), json!([]), json!({})] {
        values.push(json!({"apple":{"launchLink":v}}));
    }
    for v in [json!(null), json!(false), json!("off"), json!([])] {
        values.push(json!({"apple":v}));
    }
    values.push(invalid.clone());
    values.push(json!({"apple":{},"extra":{"launchLink":false}}));
    values.push(json!({"extra":{"apple":{"launchLink":false}}}));
    for (i, v) in values.into_iter().enumerate() {
        let (value, text) = match launch_link(&v) {
            Ok(b) => (u32::from(b), String::new()),
            Err(e) => (
                if e.to_string().contains("must be an object") {
                    2
                } else {
                    3
                },
                e.to_string(),
            ),
        };
        case(
            out,
            &format!("launch_{i}"),
            format!(
                "compare_manifest(s: {}, expected: {value}, message: {})",
                lit(v.to_string().as_bytes()),
                lit(text.as_bytes())
            ),
        );
    }
}

fn world_cases(out: &mut String) {
    let mut values = vec![
        json!({}),
        json!({"worlds":{}}),
        json!({"worlds":{"world":"exact-game-plant-life"}}),
        json!({"worlds":[]}),
        json!({"worlds":{"world":""}}),
        json!({"worlds":{"world":42}}),
        json!({"worlds":{"":"exact-game-plant-life"}}),
        json!({"worlds":{"\u{2003}":"x"}}),
        json!({"worlds":{"a":"x","b":"\t"}}),
        json!({"other":{"world":"wrong"},"worlds":{"n":" a "}}),
    ];
    values.push(json!({"worlds":{"a":"first","z":"last"}}));
    let mut seed = 1237001u32;
    for i in 0..16 {
        let mut map = serde_json::Map::new();
        for _ in 0..=i % 5 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            map.insert(
                format!("a\"λ{}", seed % 99),
                json!(format!("world-{}\n", seed >> 8)),
            );
        }
        values.push(json!({"worlds":map}));
    }
    for (i, v) in values.into_iter().enumerate() {
        let mut data = Vec::new();
        let n = match worlds(&v) {
            Ok(map) => {
                for (k, s) in &map {
                    for (tag, word) in [(1, k), (2, s)] {
                        data.push(tag);
                        data.extend((word.len() as u32).to_le_bytes());
                        data.extend(word.as_bytes());
                    }
                }
                map.len() as i32
            }
            Err(e) => {
                data = e.to_string().into_bytes();
                -1
            }
        };
        let input = if i == 10 {
            r#"{"worlds":{"z":"last","a":"first"}}"#.to_owned()
        } else {
            v.to_string()
        };
        if i == 10 {
            assert_eq!(serde_json::from_str::<Value>(&input).unwrap(), v);
        }
        case(
            out,
            &format!("worlds_{i}"),
            format!(
                "compare_worlds(s: {}, expected: {n}, data: {})",
                lit(input.as_bytes()),
                lit(&data)
            ),
        );
    }
}

fn plist_cases(out: &mut String) {
    let mut inputs = vec![
        ("org.exact.hello", false, false, false, json!({})),
        ("org.exact.plant-life", false, true, false, json!({})),
        ("org.exact.notes", false, false, true, json!({})),
        (
            "org.exact.hello",
            false,
            false,
            false,
            json!({"open_url":{"schemes":["vscode"]}}),
        ),
        (
            "org.exact.hello",
            false,
            false,
            false,
            json!({"host":{"ios":{"urlSchemes":["pocketlab-exact","EXACT3","exact3-hello","Pocketlab-Exact","lab.v2"]}}}),
        ),
        (
            "org.exact3.A.b-",
            true,
            true,
            true,
            json!({"host":{"ios":{"urlSchemes":["&","<&","X","x",null]}},"open_url":{"schemes":["x","x",false]}}),
        ),
        (
            "---",
            false,
            false,
            false,
            json!({"host":{"ios":{"urlSchemes":[]}}}),
        ),
    ];
    for orientation in [
        "natural",
        "portrait-secondary",
        "landscape",
        "any",
        "portrait",
        "landscape-primary",
        "landscape-secondary",
        "unknown",
    ] {
        inputs.push(("org.exact.hello",true,false,true,json!({"orientation":orientation,"host":{"ios":{"statusBarHidden":true,"alternativeNames":[{"name":"Hello","pronunciationHint":"hi"},{"name":"2"},{}]}}})));
    }
    for i in 0..8 {
        inputs.push(("org.exact.skeleton.Foo..BOO",i&1!=0,i&2!=0,i&4!=0,
            json!({"host":{"ios":{"urlSchemes":[format!("x{i}"),"X1","x1","EXACT3-foo-boo"]}},"open_url":{"schemes":["vscode","lab.v2"]}})));
    }
    for (i, (id, images, refresh, multiple, json)) in inputs.into_iter().enumerate() {
        let input = json.to_string();
        let manifest = contract::Manifest {
            json,
            ..Default::default()
        };
        let opts = plist_options(id, "Hello", images, refresh, multiple, vec![], &manifest);
        let expected = exact_apple_stamp::plist::render_info_plist(&opts);
        if i == 0 {
            assert_eq!(expected, plist(id, false));
        }
        if i < 2 {
            assert_eq!(expected, plist_for_world(id, false, refresh));
        }
        if i == 2 {
            assert_eq!(
                expected,
                plist_with_network(id, "Hello", false, false, true)
            );
        }
        case(out,&format!("plist_{i}"),format!("compare_plist(id: {}, manifest: {}, images: {images}, refresh: {refresh}, multiple: {multiple}, expected: {})",
            lit(id.as_bytes()),lit(input.as_bytes()),lit(expected.as_bytes())));
    }
}
fn marker_cases(out: &mut String) {
    let words = [
        "exact_host_create",
        "--open-own-url",
        "ownURL",
        "org.exact.launch",
        "exact_session_development_sites",
        "accessibility automation entry unavailable",
        "revisionWork",
        "sceneDidBecomeActive",
        "org.exact.skeleton",
        "exact-launch-mark",
        "exact_snapshot_admits_canvas",
    ];
    let mut index = 0;
    let mut probe = |sym: &str, bin: &[u8], mask: u8| {
        let on = |bit: u8| mask & (1u8 << bit) != 0;
        let result = verify_executable_markers(
            sym,
            bin,
            MarkerExpectations {
                flavor: "release",
                platform: "device",
                development: on(0),
                reference: on(1),
                resident: on(2),
                launch_marks: on(3),
                notes_checks: on(4),
                observed: on(5),
                own_observed: on(6),
                admits_canvas: on(7),
                sites_symbol: words[4],
            },
        );
        let answer = match result {
            Ok(()) => 0,
            Err(e) => {
                let text = e.to_string();
                let pos = words
                    .iter()
                    .position(|w| text.contains(&format!("{w:?}")))
                    .unwrap() as i64
                    + 1;
                if text.contains(" holds ") {
                    pos
                } else {
                    assert!(text.contains(" lacks "));
                    -pos
                }
            }
        };
        let flags: Vec<_> = (0..8).map(|i| on(i) as u8).collect();
        case(
            out,
            &format!("markers_{index}"),
            format!(
                "at_publication_markers(symbols: {}, binary: {}, sites: {}, flags: {})=={answer}",
                lit(sym.as_bytes()),
                lit(bin),
                lit(words[4].as_bytes()),
                lit(&flags)
            ),
        );
        index += 1;
    };
    probe("T _exact_snapshot_create\n", b"", 128);
    probe("T _exact_snapshot_admits_canvas\n", b"", 0);
    for suffix in ["\n", "\r\n", "\r", "\t", "", "x", "\r\r\n"] {
        probe(&format!("alternate_development_sites{suffix}"), b"\xff", 0);
    }
    for mask in [0u8, 253, 1, 3, 2, 255, 4, 128] {
        let d = mask & 1 != 0;
        let own = mask & 3 == 1;
        let want = [
            mask & 4 != 0,
            d,
            d,
            mask & 8 != 0,
            own,
            mask & 16 != 0,
            own,
            d,
            mask & 32 != 0,
            mask & 64 != 0,
            mask & 128 != 0,
        ];
        for flip in 0..=11 {
            let mut sym = String::new();
            let mut bin = vec![255];
            for (i, word) in words.iter().enumerate() {
                if want[i] ^ (i == flip) {
                    if matches!(i, 0 | 4 | 6 | 7 | 10) {
                        sym += word;
                        sym += "\n";
                    } else {
                        bin.extend_from_slice(word.as_bytes());
                        bin.push(0);
                    }
                }
            }
            probe(&sym, &bin, mask);
        }
    }
}
fn main() {
    let folder = std::path::PathBuf::from(std::env::var_os("PUBLICATION_WORK").unwrap());
    let mut out = String::new();
    manifest_cases(&mut out);
    world_cases(&mut out);
    plist_cases(&mut out);
    std::fs::write(folder.join("manifests.lsrk"), out).unwrap();
    let mut out = String::new();
    marker_cases(&mut out);
    let mut records = String::new();
    record_cases(&mut records);
    std::fs::write(folder.join("records.lsrk"), records).unwrap();
    std::fs::write(folder.join("markers.lsrk"), out).unwrap();
}

fn record_cases(out: &mut String) {
    use exact_apple_tool::build::Product;
    let mut seed = 184;
    for i in 0..16 {
        let mut product = Product {
            bundle: "A/ß.app".into(),
            executable: "A.app/foo\"\n".into(),
            identifier: "\0\u{1f}\\a\t🎵".into(),
            executable_bytes: if i == 0 { 0 } else { u64::MAX },
            bundle_bytes: i,
            ledger: Default::default(),
        };
        for key in ["", "a", "aa", "ρ", "🐳", "\r\n"]
            .into_iter()
            .take(i as usize % 7)
        {
            seed = u64::wrapping_add(u64::wrapping_mul(seed, 6364136223846793005), 1);
            product.ledger.insert(key.into(), seed);
        }
        let mut text = String::new();
        let mut ends = Vec::new();
        for s in [
            product.bundle.to_str().unwrap(),
            product.executable.to_str().unwrap(),
            &product.identifier,
        ]
        .into_iter()
        .chain(product.ledger.keys().map(String::as_str))
        {
            text.push_str(s);
            ends.push(text.len());
        }
        let mut numbers = vec![product.executable_bytes, product.bundle_bytes];
        numbers.extend(product.ledger.values());
        writeln!(out, "pub fn test_record_{i}() -> bool:\n\tfacets fuel").unwrap();
        writeln!(
            out,
            "\tvar ends: FixedArray[u32,{}]=fixed_new()",
            ends.len()
        )
        .unwrap();
        writeln!(
            out,
            "\tvar numbers: FixedArray[u64,{}]=fixed_new()",
            numbers.len()
        )
        .unwrap();
        for (j, n) in ends.iter().enumerate() {
            writeln!(out, "\tends[{j}]={n}").unwrap();
        }
        for (j, n) in numbers.iter().enumerate() {
            writeln!(out, "\tnumbers[{j}]={n}").unwrap();
        }
        writeln!(out, "\treturn compare_record(text: {}, ends: ends.as_slice(), numbers: numbers.as_slice(), expected: {})",
                 lit(text.as_bytes()),lit(&serde_json::to_vec_pretty(&product).unwrap())).unwrap();
    }
}
