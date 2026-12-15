// The host only enumerates, reads, frames replies and writes the two
// K-generated source files. Each LIST response produces new K requests.
include!("src/abi.rs");
use std::{fs, path::Path};
fn tree(root: &Path) -> Vec<u8> {
    let mut pending = vec![(2, String::new())];
    let mut files = vec![];
    while let Some((kind, rel)) = pending.pop() {
        let path = root.join(&rel);
        match kind {
            1 => {
                part(&mut files, rel.as_bytes());
                part(&mut files, &fs::read(path).unwrap());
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
                let next = run(25, &reply, rel.as_bytes()).expect("invalid directory reply");
                let mut requests = next.as_slice();
                while let Some((&tag, rest)) = requests.split_first() {
                    requests = rest;
                    pending.push((tag, text(&mut requests)));
                }
            }
            _ => unreachable!(),
        }
    }
    run(21, &files, &[]).unwrap()
}
fn main() {
    let dest = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let fixtures = Path::new("fixtures");
    println!("cargo:rerun-if-changed=fixtures");
    let mut inventory = vec![];
    for item in fs::read_dir(fixtures).unwrap() {
        part(&mut inventory, item.unwrap().file_name().as_encoded_bytes());
    }
    run(22, &inventory, &[]).expect("fixture list disagrees with table");
    let schedule = run(24, &[], &[]).unwrap();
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
    let catalog = run(27, &wire, &[]).expect("incomplete fixtures");
    let ids = run(26, &[], &[]).unwrap();
    fs::write(dest.join("ids.rs"), ids).unwrap();
    fs::write(dest.join("catalog.rs"), catalog).unwrap();
}
