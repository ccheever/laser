#[path = "adapter/document.rs"]
mod document;
#[path = "abi/proof.rs"]
mod k;
#[path = "adapter/packet.rs"]
mod packet;
#[path = "abi/queries.rs"]
mod queries;
use contract::lean;
use std::{fs, path::Path};

fn frame(rows: Vec<(String, String)>) -> Vec<u8> {
    let mut dst = vec![];
    for (a, b) in rows {
        dst.extend((a.len() as u32).to_le_bytes());
        dst.extend((b.len() as u32).to_le_bytes());
        dst.extend(a.as_bytes());
        dst.extend(b.as_bytes());
    }
    dst
}
mod negative;
fn snapshot(a: &packet::Args) -> Vec<u8> {
    let mut data = vec![0; a.words.len() * 6 + a.text.len() + 4];
    let n = k::cli_proof_render(39, &a.words, &a.text, b"app", &mut data, &mut [0; 6]).unwrap();
    assert!(n >= 0, "store refused {n}");
    data.truncate(n as usize);
    data
}
fn save_args(label: &str, a: &packet::Args) {
    fs::write(
        format!("cases/{label}.words"),
        a.words
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>(),
    )
    .unwrap();
    fs::write(format!("cases/{label}.text"), &a.text).unwrap();
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--negative") {
        return negative::check();
    }
    let mut count = 0;
    let mut failures = 0;
    let mut refusals = 0;
    for arg in std::env::args().skip(1) {
        let src = fs::read_to_string(&arg).unwrap();
        let mut file = match contract_syntax::parse(&src) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("{arg} parse {e:?}");
                continue;
            }
        };
        if let Err(e) = contract_syntax::resolve_clock_timelines(&mut file) {
            eprintln!("{arg} clock {e:?}");
            continue;
        }
        let path = Path::new(&arg);
        let dir = path.parent().unwrap().join("strings");
        let tables = if dir.is_dir() {
            let mut tables = contract_types::strings::Strings::default();
            for f in fs::read_dir(dir).unwrap() {
                let f = f.unwrap().path();
                let n = f.file_stem().unwrap().to_str().unwrap().to_owned();
                tables
                    .tables
                    .insert(n, serde_json::from_slice(&fs::read(&f).unwrap()).unwrap());
            }
            tables.base = tables.tables.keys().next().unwrap().clone();
            Some(std::sync::Arc::new(tables))
        } else {
            None
        };
        let localized = tables.is_some();
        let Ok(checked) =
            contract_types::check_all(&file, false, contract_lower::tags::style, tables)
        else {
            eprintln!("{arg} not independently checkable");
            continue;
        };
        let (mut typed, _) = contract_syntax::expand_typed(&file);
        typed.root.view = contract_lower::expand_row_deletes(&typed.root.view, &file.styles);
        for mode in 0..4 {
            let expected = match mode {
                0 => lean::emit_checked(&checked, "app").map(String::into_bytes),
                1 if localized => lean::lean_path_plain(path, "app").map(String::into_bytes),
                2 if localized => lean::lean_components_path(path, "app").map(String::into_bytes),
                3 if localized => lean::shared_expressions(&src, Some(path)).map(frame),
                1 => lean::lean_plain(&src, "app").map(String::into_bytes),
                2 => lean::lean_components(&src, "app").map(String::into_bytes),
                _ => lean::shared_expressions(&src, None).map(frame),
            };
            let packet = packet::Packet::new(&checked);
            let args = packet.document(
                match mode {
                    0 => Some(&typed.root),
                    1 => Some(&checked.expanded.root),
                    _ => None,
                },
                mode == 3,
            );
            let p = snapshot(&args);
            let mut fault = [0];
            let mut buf = vec![0; expected.as_ref().map_or(1 << 20, |b| b.len())];
            let got = match mode {
                0 | 1 => k::cli_emit_checked(&p, b"app", &mut buf, &mut fault),
                2 => k::cli_lean_components(&p, b"app", &mut buf, &mut fault),
                _ => k::cli_shared_expressions(&p, &mut buf, &mut fault),
            };
            let label = Path::new(&arg).file_stem().unwrap().to_str().unwrap();
            let expected = match expected {
                Ok(bytes) => bytes,
                Err(e) => {
                    eprintln!("{label} {mode} Rust {} {} K {got:?}", e.id, e.message);
                    refusals += 1;
                    continue;
                }
            };
            let mut info = vec![
                0;
                if mode == 3 {
                    7 + checked.expanded.thunks.len() * 3
                } else {
                    6
                }
            ];
            let mut direct = vec![0; expected.len()];
            let n = k::cli_proof_render(
                35 + mode,
                &args.words,
                &args.text,
                b"app",
                &mut direct,
                &mut info,
            )
            .unwrap();
            assert_eq!((n, info[0]), (expected.len() as i64, 0), "{arg} {mode}");
            assert!(direct == expected, "typed output {arg} {mode}");
            if mode == 3 {
                let mut pos = 0;
                assert_eq!(info[6] as usize, checked.expanded.thunks.len());
                for row in info[7..].chunks_exact(3) {
                    let a = u32::from_le_bytes(expected[pos..pos + 4].try_into().unwrap());
                    let b = u32::from_le_bytes(expected[pos + 4..pos + 8].try_into().unwrap());
                    let start = pos as u32 + 8;
                    assert_eq!(row, [start, start + a, start + a + b]);
                    pos = row[2] as usize;
                }
                assert_eq!(pos, expected.len());
            }
            if got != Ok(expected.len() as i64) || buf != expected {
                let at = buf
                    .iter()
                    .zip(&expected)
                    .position(|(a, b)| a != b)
                    .unwrap_or(0);
                eprintln!(
                    "FAIL {arg} {mode} got {got:?} fault {fault:?} at {at} of {}\nwant {:?}\n got {:?}",
                    expected.len(),
                    String::from_utf8_lossy(
                        &expected[at.saturating_sub(40)..(at + 90).min(expected.len())]
                    ),
                    String::from_utf8_lossy(&buf[at.saturating_sub(40)..(at + 90).min(buf.len())])
                );
                failures += 1;
            }
            if std::env::var_os("SAVE").is_some() {
                save_args(&format!("{label}.{mode}"), &args);
                fs::write(format!("cases/{label}.{mode}.in"), p).unwrap();
                fs::write(format!("cases/{label}.{mode}.out"), expected).unwrap();
            }
            count += 1;
        }
    }
    println!("{count} comparisons, {failures} mismatches, {refusals} upstream errors");
    assert!(count > 0 && failures == 0);
}
