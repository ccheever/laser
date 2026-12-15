// Compiled alongside the unchanged Rust modules from harvest.rs. The
// randomized document grammar varies tokens, ignored values, and keys
// while keeping the expected semantic projection independent of the K tape.
mod k {
    include!("abi/catalogue.rs");
}
const SEED: u64 = 0x174cb562a0d39;

fn random(state: &mut u64) -> usize {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*state >> 24) as usize
}

// serde_json::Error does not expose its private ErrorCode. Pin its exact
// Display labels and recover the slice cursor from byte-counted columns.
fn json_error(s: &[u8], e: &serde_json::Error) -> (u32, usize) {
    let labels = [
        "EOF while parsing a list",
        "EOF while parsing an object",
        "EOF while parsing a string",
        "EOF while parsing a value",
        "expected `:`",
        "expected `,` or `]`",
        "expected `,` or `}`",
        "expected ident",
        "expected value",
        "invalid escape",
        "invalid number",
        "number out of range",
        "invalid unicode code point",
        "control character (\\u0000-\\u001F) found while parsing a string",
        "key must be a string",
        "lone leading surrogate in hex escape",
        "trailing comma",
        "trailing characters",
        "unexpected end of hex escape",
        "recursion limit exceeded",
    ];
    let msg = e.to_string();
    let code = labels
        .iter()
        .position(|x| msg.split(" at line ").next() == Some(*x))
        .unwrap_or_else(|| panic!("{msg}")) as u32
        + 16;
    assert_eq!(code <= 19, e.is_eof());
    let off = s
        .iter()
        .enumerate()
        .filter(|(_, b)| **b == 10)
        .take(e.line() - 1)
        .last()
        .map_or(0, |(i, _)| i + 1);
    (code, off + e.column())
}

fn schemas(rounds: usize) {
    let mut seed = SEED;
    let mut tree = vec![0; 8192];
    let mut pool = vec![0; 4096];
    let mut meta = vec![0; 4096];
    let mut output = vec![0; 8192];
    let mut rejected = [0; 2];
    for request in 1..=2 {
        for case in 0..rounds {
            let r = random(&mut seed);
            let name = match case % 11 {
                0 => "".to_owned(),
                1 => format!(r"\u0061\uD83C\uDF35-{r}"),
                2 => format!(r"line\n\t\r{r}"),
                3 => format!(r#"\u0000\\\"{r}"#),
                _ => format!("t{r}"),
            };
            let noise = match r % 9 {
                0 => "true".into(),
                1 => "null".into(),
                2 => format!("{r}.1e-2"),
                3 => format!("{{\"dup\":42,\"dup\":{case}}}"),
                4 => format!("[false,\n[\r\n {r} ]]"),
                5 => format!("-{r}"),
                _ => format!("{case}"),
            };
            let mut input = if request==1 {
                format!(r#"{{"formatVersion":6, "noise":{noise},"formatVersion":7,"header":[{{"name":"{name}","codec":"string"}}],"tables":[]}}"#)
            } else {
                let space = [r"\f",r"\u000b",r"\u00a0",r"\t"," ",r"\r\n"][r%6];
                let padding = "{},".repeat(r%4);
                let high = r%400;
                format!(r#"{{"noise":{noise},"tables":[{{"name":"Heading","fields":[["level","u32",[1,{high}]]]}}],"field_traits":{{"keyboard":[["a{space}b {name}"]]}},"roles":[{{"name":"{name}","aliases":["x","y"]}}],"states":[{padding}{{"name":"valued"}},{{"name":"valued","prop":"disabled","word":"false"}}]}}"#)
            }.into_bytes();
            match case % 13 {
                0 => input.truncate(r % input.len()),
                1 => input.push((case / 13) as u8),
                2 => input[0] = 255,
                3 => {
                    let pos = input.iter().position(|&b| b == b'"').unwrap() + 1;
                    input[pos] = (case / 13 % 32) as u8;
                }
                4 => input.extend_from_slice(b"\n  \r\t"),
                5 => input = format!("{}0{}", "[".repeat(128), "]".repeat(128)).into_bytes(),
                6 => input
                    .splice(1..1, br#""bad":"\ud800","#.iter().copied())
                    .for_each(drop),
                _ => {}
            }
            let original = serde_json::from_slice::<serde_json::Value>(&input);
            let status = k::cp_catalogue_generate(
                request,
                u32::from(request == 2),
                &input,
                &mut tree,
                &mut pool,
                &mut meta,
                &mut output,
            )
            .unwrap_or_else(|e| panic!("schema trap {case} {input:?}: {e:?}"));
            if let Ok(value) = original {
                assert_eq!(status, 0, "case {case}: {input:?}");
                let mut expected = Vec::<(u32, String, u32, u32)>::new();
                if request == 1 {
                    expected.push((
                        12,
                        format!("header.{}", value["header"][0]["name"].as_str().unwrap()),
                        1,
                        0,
                    ));
                    for (id, key) in ["strings", "code", "data"].into_iter().enumerate() {
                        expected.push((11, format!("pool.{key}"), id as u32, 0));
                    }
                } else {
                    let bounds = &value["tables"][0]["fields"][0][2];
                    expected.push((16, "level".into(), 1, bounds[1].as_u64().unwrap() as u32));
                    for token in value["field_traits"]["keyboard"][0][0]
                        .as_str()
                        .unwrap()
                        .split_ascii_whitespace()
                    {
                        expected.push((5, token.into(), 0, 0));
                    }
                    let role = &value["roles"][0];
                    for name in
                        std::iter::once(&role["name"]).chain(role["aliases"].as_array().unwrap())
                    {
                        expected.push((3, name.as_str().unwrap().into(), 0, 0));
                    }
                    let states = value["states"].as_array().unwrap();
                    for (i, state) in states.iter().enumerate() {
                        if let Some(prop) = state["prop"].as_str() {
                            let id = catalog::PROPS.iter().find(|row| row.1 == prop).unwrap().0;
                            expected.push((
                                4,
                                state["word"].as_str().unwrap().into(),
                                id as u32,
                                1 << i,
                            ));
                        }
                    }
                    let valued = states
                        .iter()
                        .position(|row| row["name"] == "valued")
                        .unwrap();
                    expected.push((17, "valued".into(), 1 << valued, 0));
                }
                assert_eq!(meta[0] as usize, expected.len(), "case {case}: {input:?}");
                for (row, (g, key, v, w)) in meta[2..].chunks_exact(5).zip(expected) {
                    let start = row[1] as usize;
                    let bytes = &output[start..start + row[2] as usize];
                    assert_eq!(
                        (row[0], bytes, row[3], row[4]),
                        (g, key.as_bytes(), v, w),
                        "case {case}: {input:?}"
                    );
                }
            } else {
                let err = original.unwrap_err();
                let (code, offset) = json_error(&input, &err);
                assert_eq!(
                    (status, tree[0] as usize),
                    (code, offset),
                    "case {case}: {input:?}, {err}"
                );
                let n = k::cp_catalogue_diagnostic(status, &[], &mut output).unwrap();
                assert_eq!(
                    std::str::from_utf8(&output[..n as usize]).unwrap(),
                    err.to_string().split(" at line ").next().unwrap(),
                    "case {case}: {input:?}"
                );
                rejected[request as usize - 1] += 1;
            }
        }
    }
    println!("schemas {rounds} {} {}", rejected[0], rejected[1]);
}

fn keys(rounds: usize) {
    let mut seed = SEED;
    let mut storage = [0; 8192];
    let data = Box::leak(Box::new(Data {
        viewport: Some(()),
        terminal_surface: Some(()),
        host_facts: Some(()),
        accounts: true,
    }));
    let links = Links {
        data: Some(data),
        opcodes: |s| s == "ok",
    };
    let prefixes = [
        "style.",
        "node.",
        "opcode.",
        "resource.",
        "send.",
        "completion.",
        "stdlib.",
        "types.kind.",
        "prop.",
        "",
        "value.prop.",
    ];
    let keys = [
        "",
        "é",
        "a\0b",
        "\n",
        "rotate",
        "exactTime",
        "semanticTag",
        "local/",
        "ok",
        "image",
        "exactSignIn",
        "GET",
        "graphql",
    ];
    for case in 0..rounds {
        let r = random(&mut seed);
        let prefix = prefixes[r % prefixes.len()];
        let part = keys[(r / 16) % keys.len()];
        let suffix = match case % 12 {
            0 | 1 | 2 => part.to_owned(),
            3 => support::SUPPORT[r % support::SUPPORT.len()].0.to_owned(),
            4 => support::UNREAD[r % support::UNREAD.len()].0.to_owned(),
            5 => format!("{}.{part}", r as u8 as char),
            _ => format!("{part}.{r}"),
        };
        let prefix = if matches!(case % 12, 3 | 4) {
            ""
        } else {
            prefix
        };
        let key = catalog::qualified(prefix, &suffix);
        let bytes = key.as_bytes();
        let size =
            k::cp_catalogue_qualified(prefix.as_bytes(), suffix.as_bytes(), &mut storage).unwrap();
        assert_eq!(size, key.len() as i64, "{case} {key:?}");
        assert_eq!(&storage[..key.len()], bytes, "{case} {key:?}");
        let host = [
            AdmissionHost::Portable,
            AdmissionHost::UIKit,
            AdmissionHost::AppKit,
            AdmissionHost::AndroidCanvas,
        ][r % 4];
        let ui = r & 8 != 0;
        assert_eq!(
            k::cp_catalogue_lookup(bytes, 0).unwrap(),
            lower(support::lookup(&key)),
            "{case} {key:?}"
        );
        assert_eq!(
            k::cp_lookup_for(bytes, ui, host as u32, 0).unwrap(),
            lower(support::lookup_for(&key, ui, host)),
            "{case} {key:?}"
        );
        assert_eq!(
            k::cp_catalogue_terminal_style(bytes).unwrap(),
            lower(terminal::style(&key)),
            "{case} {key:?}"
        );
        assert_eq!(
            k::cp_catalogue_terminal_lookup(bytes).unwrap(),
            lower(terminal::lookup(&key)),
            "{case} {key:?}"
        );
        assert_eq!(
            k::cp_unread_key(NONE, r as u32, bytes).unwrap(),
            support::unread_key::<{ u32::MAX }>(r as u32, &key),
            "{case} {key:?}"
        );
        let positive = |_: &str| ui.then_some(Lower::Metadata);
        let (routed, controls) = (r & 16 != 0, r & 32 != 0);
        let expected = links.supports::<true, 128>(&key, &positive, routed, controls);
        let request = k::cp_catalogue_request(bytes).unwrap();
        assert_eq!(
            request,
            if key.starts_with("opcode.") { 2 } else { 1 },
            "{case} {key:?}"
        );
        let reply = if request == 2 {
            (links.opcodes)(&key[7..])
        } else {
            ui
        };
        assert_eq!(
            k::cp_supports(bytes, 128, 31, routed, controls, reply).unwrap(),
            expected,
            "{case} {key:?}"
        );

        let mut b = PlanBuilder::new(0, 0);
        let id = b.source(&key, &[], TypesId(0));
        let package = if r & 64 != 0 { "local/x" } else { "app" };
        let tag = if ui { 2 } else { 1 };
        b.module(id, ("", package), "read", false, ui, "", "", "");
        b.fetch(id, &key, "", "", &[], &[], part, "", "");
        let sources = rows::Sources::new(b.plan());
        let kind = sources.kind(&key);
        let len = bytes.len() as u32;
        storage[bytes.len()..bytes.len() + package.len()].copy_from_slice(package.as_bytes());
        let text = &storage[..bytes.len() + package.len()];
        let rows = [0, len, 0, 0, 0, 0, len, len, package.len() as u32, tag];
        let mut kinds = [0; 2];
        assert_eq!(
            k::cp_sources_new(text, &rows, &mut kinds).unwrap(),
            0,
            "{case} {key:?}"
        );
        let actual = match k::cp_sources_kind(text, &rows, &kinds, bytes).unwrap() {
            0 => key.as_str(),
            8 => "fetches",
            9 => "modules",
            10 => "modules.live",
            11 => "sources",
            v => panic!("{case} {key:?} {v}"),
        };
        assert_eq!(actual, kind, "{case} {key:?}");
        let mut names = vec![];
        catalog::features(b.plan(), &mut |n, _| {
            if n.starts_with("fetches.") {
                names.push(n.to_owned())
            }
        });
        let mask = k::cp_features(15, &[0, 0, 0], bytes, part.as_bytes()).unwrap();
        assert_eq!(mask, feature_mask(&names), "{case} {key:?} {part:?}");
    }
    println!("keys {rounds}");
}

fn main() {
    let rounds = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    schemas(rounds);
    keys(rounds);
}
