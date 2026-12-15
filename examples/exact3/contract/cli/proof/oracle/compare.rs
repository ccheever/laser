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
            let p = packet.document(
                match mode {
                    0 => Some(&typed.root),
                    1 => Some(&checked.expanded.root),
                    _ => None,
                },
                mode == 3,
            );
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
                fs::write(format!("cases/{label}.{mode}.in"), p).unwrap();
                fs::write(format!("cases/{label}.{mode}.out"), expected).unwrap();
            }
            count += 1;
        }
    }
    println!("{count} comparisons, {failures} mismatches, {refusals} upstream errors");
    assert!(count > 0 && failures == 0);
}
