// The host only enumerates, reads, frames replies and writes the two
// K-generated source files. Each LIST response produces new K requests.
include!("src/abi.rs");
use std::{ffi::OsStr, fs, os::unix::ffi::OsStrExt, path::Path};
fn queue(op: u32, pending: &[u8], issued: &[u8]) -> Vec<u8> {
    let mut out = vec![0; wire_capacity(pending.len(), issued.len()).unwrap()];
    let n = k::dg_queue(op, pending, issued, &mut out).unwrap();
    assert!(n <= out.len() as u64);
    out.truncate(n as usize);
    out
}
fn tree(root: &Path) -> Vec<u8> {
    let mut pending = queue(43, &[], &[]);
    let mut files = vec![];
    while let Some((&kind, mut request)) = pending.split_first() {
        let rel = take(&mut request);
        let path = root.join(OsStr::from_bytes(rel));
        let issued = match kind {
            1 => {
                // include_bytes! opens the file at compile time, as in the original.
                part(&mut files, rel);
                part(&mut files, &[]);
                vec![]
            }
            2 => {
                let mut reply = vec![0];
                match fs::read_dir(path) {
                    Err(_) => reply[0] = 1,
                    Ok(entries) => {
                        for entry in entries {
                            let Ok(entry) = entry else {
                                reply[0] = 2;
                                break;
                            };
                            reply.push(if entry.path().is_dir() { 2 } else { 1 });
                            part(&mut reply, entry.file_name().as_encoded_bytes());
                        }
                    }
                }
                run(25, &reply, rel).expect("invalid directory reply")
            }
            _ => unreachable!(),
        };
        pending = queue(44, &pending, &issued);
    }
    run(21, &files, b"source").unwrap()
}
fn build(table: &[u8], op: u32, payload: &[u8]) -> Vec<u8> {
    let mut cap =
        wire_capacity(table.len(), payload.len()).expect("build input exceeds ABI capacity");
    loop {
        let mut dst = vec![0; cap];
        let result = k::dg_compile(
            op,
            table,
            payload,
            &mut vec![0; cap / 2],
            &mut vec![0; cap],
            &mut vec![0; cap],
            &mut vec![0; cap],
            &mut dst,
        )
        .unwrap();
        if result == u64::MAX {
            cap = larger_capacity(cap).expect("build output exceeds ABI capacity");
            continue;
        }
        match result >> 32 {
            0 => {
                dst.truncate(usize::try_from(result).unwrap());
                return dst;
            }
            3 => {
                let size = usize::try_from(result & u64::from(u32::MAX)).unwrap();
                eprintln!("error: {}", std::str::from_utf8(&dst[..size]).unwrap());
                std::process::exit(1);
            }
            _ => panic!("diagnostic build request {op} refused"),
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=tables/diagnostics.toml");
    let table = fs::read("tables/diagnostics.toml").unwrap();
    build(&table, 42, &[]);
    let dest = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    fs::write(dest.join("applicability.txt"), run(41, &[], &[]).unwrap()).unwrap();
    let fixtures = Path::new("fixtures");
    println!("cargo:rerun-if-changed=fixtures");
    let mut inventory = vec![];
    for item in fs::read_dir(fixtures).unwrap() {
        let item = item.unwrap();
        part(&mut inventory, item.file_name().as_encoded_bytes());
        inventory.push(u8::from(item.path().join("record.json").is_file()));
        inventory.extend(queue(45, &[], &tree(&item.path().join("input"))));
    }
    build(&table, 28, &inventory);
    let schedule = build(&table, 24, &[]);
    let mut requests = schedule.as_slice();
    let mut wire = vec![];
    while !requests.is_empty() {
        part(&mut wire, take(&mut requests));
        for _ in 0..3 {
            let (&kind, rest) = requests.split_first().unwrap();
            requests = rest;
            let path = fixtures.join(text(&mut requests));
            let reply = match kind {
                1 => fs::read(path).unwrap(),
                2 => tree(&path),
                _ => unreachable!(),
            };
            part(&mut wire, &reply);
        }
    }
    let catalog = build(&table, 27, &wire);
    let ids = build(&table, 26, &[]);
    fs::write(dest.join("ids.rs"), ids).unwrap();
    fs::write(dest.join("catalog.rs"), catalog).unwrap();
}
