// Standalone native comparison. Both sides use exactly the same checked
// arguments and the same valid core Wasm, including private custom bytes.
#![allow(dead_code)]
mod module_cases;
mod module_grammar;
mod manifest_grammar;
mod module {
    include!(concat!(env!("TMPDIR"), "/drawing_module.rs"));
}
include!(concat!(env!("TMPDIR"), "/pixels.rs"));
#[path = "adapter/wire.rs"]
mod wire;
mod k {
    include!(concat!(env!("TMPDIR"), "/webdraw.rs"));
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}

mod drawing_layout {
    include!(concat!(env!("TMPDIR"), "/drawing_layout.rs"));
    use crate::{k, wire};
    // Exercise both selected and skipped calls. All expected layouts and
    // repeated-call errors come from Layout::read and Layout::difference.
    fn select(x: u32, args: &[SurfaceType], input: &[u8], dst: &mut [u8]) -> bool {
        let name = format!("λ-{x}");
        let mut chosen = Vec::new();
        wire::bytes(&mut chosen, name.as_bytes());
        let mut calls = Vec::new();
        wire::bytes(&mut calls, b"excluded");
        calls.extend([1, 1, 0, 0, 0, 0]);
        wire::bytes(&mut calls, &[]);
        let mut expected = chosen.clone();
        let other = x % 13 == 0;
        let reference = if other {
            vec![SurfaceType::Number]
        } else {
            args.to_vec()
        };
        let first = wire::wire(&reference);
        wire::bytes(&mut expected, &first);
        for values in [&first[..], input] {
            calls.extend(&chosen);
            calls.extend([0, 1, 0, 0, 0, 1]);
            wire::bytes(&mut calls, values);
        }
        let answer = Layout::read(&reference).and_then(|a| {
            Layout::read(args).and_then(|b| match b.difference(&a, "call", "first call") {
                Some(e) => Err(e),
                None => Ok(()),
            })
        });
        let mut info = [0u32];
        let n = k::web_draw_select_calls(&calls, &chosen, &mut info, dst).unwrap();
        let ok = answer.is_ok();
        if let Err(e) = answer {
            expected = format!("Drawer {name}: {e}").into_bytes();
        }
        assert_eq!(
            (info[0], n),
            (if ok { 0 } else { 5 }, expected.len() as i64),
            "{calls:?}"
        );
        assert_eq!(&dst[..n as usize], expected, "{calls:?}");
        ok
    }
    pub fn exercise(x: u32, dst: &mut [u8]) -> (bool, Option<bool>, bool) {
        use SurfaceType::*;
        let atom = match x % 7 {
            0 => Number,
            1 => Bool,
            2 => String,
            3 => Enum(vec![
                format!("word-{x}"),
                format!("λ🦀{}\n\t\u{301}", char::from((x >> 12) as u8)),
            ]),
            4 => Option,
            5 => Unit,
            _ => Number,
        };
        let mut args = vec![Record(vec![
            (format!("field-{x}"), atom),
            ("type".into(), Bool),
        ])];
        if x & 8 != 0 {
            args[0] = List(Box::new(args[0].clone()))
        }
        if x & 16 != 0 {
            args.push(List(Box::new(String)))
        }
        let input = wire::wire(&args);
        let selected = select(x, &args, &input, dst);
        let mut info = [0; 3];
        let n = k::web_layout_from_contract(&input, 0, 0, &mut info, dst).unwrap();
        let layout = match Layout::read(&args) {
            Err(e) => {
                assert_eq!(info[0], 5);
                assert_eq!(&dst[..n as usize], e.as_bytes());
                return (false, None, selected);
            }
            Ok(layout) => layout,
        };
        let signature = layout.descriptor();
        let mut writers = BTreeSet::new();
        layout.writers(&mut writers);
        let mask = writers
            .iter()
            .fold(0, |bits, k| bits | (1u32 << (*k as u32)));
        assert_eq!(info, [0, layout.fixed_input_bytes() as u32, mask]);
        assert_eq!(&dst[..n as usize], signature.as_bytes());
        let n = k::web_layout_rust(&input, &mut info, dst).unwrap();
        assert_eq!(&dst[..n as usize], layout.rust().as_bytes(), "{input:?}");
        let mut sig = match (x >> 7) % 12 {
            0 => format!(r#"{{"extra":{x},"args":[]}}"#),
            1 => format!(r#"{{"version":3,"args":[{{"Scalar":"bad{x}"}}]}}"#),
            2 => format!(r#"{{"args":[],"version":3,"other":[{{"n":{x}}}]}}"#),
            3 => format!(
                r#"{{"args":[{{"List":{{"List":{{"Record":[]}}}}}}],"version":3,"id":{x}}}"#
            ),
            4 => format!(r#"{{"version":{x},"version":3}}"#),
            5 => format!("{{\n \"other\":{x},\n"),
            _ if x & 32 == 0 => signature,
            _ => signature.replace("\"version\":3", "\"version\":2"),
        }
        .into_bytes();
        if x % 17 == 0 {
            sig.push((x >> 24) as u8 | 128);
        }
        let id = signature_id(&sig) ^ ((x >> 6) & 1);
        let error = layout.verify(&sig, id).err().unwrap_or_default();
        let n = k::web_draw_selected(&input, &sig, 1, id, dst).unwrap();
        assert_eq!(
            n,
            error.len() as i64,
            "{sig:?}, expected {error}, K {:?}",
            std::string::String::from_utf8_lossy(&dst[..n.max(0) as usize])
        );
        assert_eq!(&dst[..n as usize], error.as_bytes(), "{sig:?}");
        (true, Some(error.is_empty()), selected)
    }
}

// A separate measurement for malformed signatures. Keep every disagreement
// visible even when the fixed oracle and the generated shape grammar agree.
fn edited() {
    let (layout, sig, id) = drawing_layout::number();
    let mut dst = [0; 4096];
    let alphabet = b"{}[]:,\"\\-/0123456789truefalsnulargScommberN \n\t\x00\xff";
    let seed = 0x7d1a96b5u32;
    let mut state = seed;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize
    };
    let mut counts = [0usize; 4];
    let mut first = serde_json::Value::Null;
    for _ in 0..1_000_000 {
        let mut raw = sig.clone();
        for _ in 0..=next() % 3 {
            let at = next() % raw.len();
            let byte = alphabet[next() % alphabet.len()];
            match next() % 3 {
                0 => raw.insert(at, byte),
                1 => {
                    raw.remove(at);
                }
                _ => raw[at] = byte,
            }
        }
        let expected = layout.verify(&raw, id).err().unwrap_or_default();
        let n = k::web_draw_selected(&[0], &raw, 1, id, &mut dst)
            .unwrap_or_else(|e| panic!("{raw:?} {e:?}"));
        assert!(n >= 0, "{raw:?} K returned {n}");
        let got = std::str::from_utf8(&dst[..n as usize]).unwrap();
        let class = if expected == got {
            usize::from(!got.is_empty())
        } else if expected.is_empty() != got.is_empty() {
            3
        } else {
            2
        };
        counts[class] += 1;
        if class >= 2 && first.is_null() {
            first = serde_json::json!({"input_hex":hex(&raw),"rust":expected,"k":got});
        }
    }
    let report = serde_json::json!({"seed":seed,"inputs":counts.iter().sum::<usize>(),
        "accepted":counts[0],"identical_refusals":counts[1],"different_refusals":counts[2],
        "different_decisions":counts[3],"first_difference":first});
    println!("{report}");
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("edited") {
        return edited();
    }
    if std::env::args().nth(1).as_deref() == Some("modules") {
        return modules();
    }
    if std::env::args().nth(1).as_deref() == Some("manifests") {
        return manifests();
    }
    let (layout, sig, id) = drawing_layout::number();
    let run = r#"(func (export "draw_run") (param i32 i32 i32) (result i32) i32.const 0)"#;
    let mut modules = Vec::new();
    for extra in [
        "",
        r#"(data (i32.const 16) "abc")"#,
        r#"(data "passive")"#,
        r#"(data (i32.add (i32.const -1) (i32.const 9)) "12345678")"#,
        r#"(data (i32.mul (i32.const -2147483644) (i32.const 2)) "blob")"#,
        r#"(global $g i32 (i32.const 16)) (data (global.get $g) "g")"#,
        r#"(func $init) (start $init)"#,
        "explicit",
    ] {
        let mut bytes = module_cases::build(
            &sig,
            id,
            1,
            16384,
            run,
            if extra == "explicit" { "" } else { extra },
        );
        let at = bytes
            .windows(5)
            .position(|w| w == [0x41, 0x80, 0x80, 1, 0x0b])
            .unwrap()
            + 1;
        if extra == "explicit" {
            bytes.extend([11, 15, 1, 2, 0, 0x41, 4, 0x0b, 8]);
            bytes.extend(b"12345678");
        }
        bytes.extend([0, 6, 1, b'x', 0, 0, 0, 0]);
        modules.push((bytes, at));
    }
    let mut dst = [0; 4096];
    let mut counts = [[0u32; 2]; 4];
    let mut x = 0x9e3779b9u32;
    while counts
        .iter()
        .any(|entry| entry.iter().sum::<u32>() < 1_000_000)
    {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let (ok, sig, selected) = drawing_layout::exercise(x, &mut dst);
        counts[0][ok as usize] += 1;
        counts[3][selected as usize] += 1;
        if let Some(valid) = sig {
            counts[1][valid as usize] += 1
        }
        let variant = ((x >> 12) as usize) % modules.len();
        let (bytes, position) = &mut modules[variant];
        let at = *position;
        let tail = bytes.len() - 4;
        let heap = if x % 31 == 0 { 8 } else { x % 72000 };
        bytes[at..at + 3].copy_from_slice(&[
            (heap as u8) | 128,
            ((heap >> 7) as u8) | 128,
            (heap >> 14) as u8,
        ]);
        bytes[tail..].copy_from_slice(&x.to_le_bytes());
        let pages = if x % 11 == 0 { 2 } else { 1 };
        let (status, pixels, data) = match module::check(bytes, pages, &layout) {
            Ok(m) => (0, u32::from(m.pixels), m.bytes),
            Err(e) => (5, 0, e.into_bytes()),
        };
        let mut info = [0; 2];
        let n = k::web_draw_module(bytes, &[0], pages as u32, &mut info, &mut dst).unwrap();
        assert_eq!(info, [status, pixels], "{bytes:?}");
        assert_eq!(&dst[..n as usize], data, "{bytes:?}");
        counts[2][(status == 0) as usize] += 1;
    }
    println!("{counts:?}");
}

// R11 for the drawer reader: one million validated modules from the grammar
// in module_grammar.rs, compared on status, output kind and every byte of
// the served module or the diagnostic.
fn modules() {
    let (layout, sig, id) = drawing_layout::number();
    let mut dst = vec![0u8; 1 << 16];
    let counts = module_grammar::run(&sig, id, 1_000_000, |bytes, pages| {
        let rust = match module::check(bytes, pages, &layout) {
            Ok(m) => format!("ok {} {}", u8::from(m.pixels), hex(&m.bytes)),
            Err(e) => format!("error {e}"),
        };
        let mut info = [0; 2];
        let n = k::web_draw_module(bytes, &[0], pages as u32, &mut info, &mut dst).unwrap();
        let k = if n < 0 {
            format!("K returned {n}")
        } else if info[0] == 0 {
            format!("ok {} {}", info[1], hex(&dst[..n as usize]))
        } else {
            format!("error {}", String::from_utf8_lossy(&dst[..n as usize]))
        };
        let accepted = rust.starts_with("ok");
        (accepted, rust, k)
    });
    let first = counts.first.as_ref().map(|(bytes, pages, rust, k)| {
        serde_json::json!({"input_hex":hex(bytes),"pages":pages,"rust":rust,"k":k})
    });
    let report = serde_json::json!({"generated":counts.generated,"skipped_by_validator":counts.skipped,
        "compared":counts.accepted+counts.refused+counts.different,"accepted":counts.accepted,
        "identical_refusals":counts.refused,"different":counts.different,"first_difference":first});
    println!("{report}");
}

fn k_call(mut call: impl FnMut(&mut [u32], &mut [u8]) -> i64) -> ([u32; 3], Vec<u8>) {
    // Start from the largest answer so far, so a call is not repeated.
    thread_local!(static SIZE: std::cell::Cell<usize> = std::cell::Cell::new(1 << 12));
    let mut dst = vec![0u8; SIZE.with(|c| c.get())];
    loop {
        let mut info = [0u32; 3];
        let n = call(&mut info, &mut dst);
        if n == -1 {
            dst.resize(dst.len() * 2, 0);
            SIZE.with(|c| c.set(dst.len()));
            continue;
        }
        assert!(n >= 0, "K returned {n}");
        dst.truncate(n as usize);
        return (info, dst);
    }
}

// R11 for the manifest reader and the two publication roots.
fn manifests() {
    let (docs, rows, different, first) = manifest_grammar::manifests(
        |m| {
            let (info, keys) = k_call(|info, dst| k::web_draw_manifest_names(m, info, dst).unwrap());
            (info[0], keys)
        },
        |m, name| {
            let (info, path) = k_call(|info, dst| k::web_draw_manifest_row(m, name, info, dst).unwrap());
            (info[0], u64::from(info[1]) | u64::from(info[2]) << 32, path)
        },
    );
    let (inserted, insert_differences, insert_first) = manifest_grammar::inserts(|before, key, content| {
        k_call(|_, dst| k::web_draw_publish_input(before, key, content, dst).unwrap()).1
    });
    // Asset publication over the six Rust emit inputs and random held maps.
    let rows_tsv = std::fs::read_to_string("oracle/vectors.tsv").unwrap();
    let unhex = |s: &str| (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect::<Vec<u8>>();
    let emits: Vec<(u8, Vec<u8>)> = rows_tsv.lines().filter(|l| l.starts_with("emit\t"))
        .map(|l| { let f: Vec<&str> = l.split('\t').collect(); (f[1].parse().unwrap(), unhex(f[2])) }).collect();
    // K's own emitted bundle for each input; the emit vectors hold it to Rust.
    let bundles: Vec<Vec<u8>> = emits.iter().map(|(t, s)| k_call(|_, dst| k::web_drawing_emit(s, *t, dst).unwrap()).1).collect();
    let mut r = manifest_grammar::Rng(0x0a55_e75e_ed00_0001);
    let (mut published, mut publish_differences, mut publish_first) = (0u64, 0u64, None);
    while published < manifest_grammar::total() {
        if published % 100_000 == 0 { eprintln!("publications {published}"); }
        let i = r.below(emits.len() as u64) as usize;
        let (t, s) = &emits[i];
        let mut input = bundles[i].as_slice();
        let url = drawing_take(&mut input).to_vec();
        let names = drawing_take(&mut input).to_vec();
        let mut held = manifest_grammar::files(&mut r);
        if r.below(2) == 0 {
            // A held path equal to one the carrier publishes.
            let mut probe = input;
            let path = String::from_utf8(drawing_take(&mut probe).to_vec()).unwrap();
            held.insert(path, b"stale".to_vec());
        }
        let before = manifest_grammar::flat(&held);
        while !input.is_empty() {
            let path = String::from_utf8(drawing_take(&mut input).to_vec()).unwrap();
            held.insert(path, drawing_take(&mut input).to_vec());
        }
        let mut want = Vec::new();
        wire::bytes(&mut want, &url);
        wire::bytes(&mut want, &names);
        want.extend(manifest_grammar::flat(&held));
        let got = k_call(|_, dst| k::web_drawing_publish(s, *t, &before, dst).unwrap()).1;
        published += 1;
        if got != want {
            publish_differences += 1;
            publish_first.get_or_insert_with(|| format!("publish {t} into {before:?}"));
        }
    }
    let report = serde_json::json!({"manifests":docs,"rows":rows,"manifest_differences":different,
        "inserts":inserted,"insert_differences":insert_differences,
        "publications":published,"publication_differences":publish_differences,
        "first_difference":first.or(insert_first).or(publish_first)});
    println!("{report}");
}

fn drawing_take<'a>(input: &mut &'a [u8]) -> &'a [u8] {
    let n = u32::from_le_bytes(input[..4].try_into().unwrap()) as usize;
    let (a, b) = input[4..].split_at(n);
    *input = b;
    a
}
