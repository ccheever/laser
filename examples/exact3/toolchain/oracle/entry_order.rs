// Rust's PathBuf ordering is the reference used in payload::verify_walk.
// Supply unsorted completions without making the host create a million files.
mod xtc;
use std::path::PathBuf;

fn siblings(seed: &mut u64, directory: bool) -> Vec<String> {
    let mut names: Vec<_> = ["a", "aa", "aaa", "é", "e\u{301}", "🚲", "Z"]
        .map(str::to_owned)
        .into();
    if directory {
        names.push("m".to_owned());
    }
    while names.len() < 32 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        names.push(format!("{:x}-{}", *seed >> 32, names.len()));
    }
    for i in (1..names.len()).rev() {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        names.swap(i, (*seed >> 32) as usize % (i + 1));
    }
    names
}

fn spelling(bytes: &[u8], id: u64) -> &str {
    let i = id as usize;
    let n = u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()) as usize;
    std::str::from_utf8(&bytes[i + 4..i + 4 + n]).unwrap()
}

fn tree(seed: &mut u64, windows: bool, reparse: bool) -> (usize, usize) {
    let initial = *seed;
    let root = siblings(seed, true);
    let children = siblings(seed, false);
    let mut expected: Vec<_> = root.iter().map(PathBuf::from).collect();
    if !reparse {
        expected.extend(children.iter().map(|s| PathBuf::from("m").join(s)));
    } else {
        expected.retain(|p| p.as_path() <= std::path::Path::new("m"));
    }
    expected.sort();
    let mut job = vec![0; 32];
    let mut bytes = vec![0; 4];
    let mut reply = [0; 8];
    let mut sorted = expected.iter();
    let mut listing = root.iter();
    let mut action = 0;
    let mut stats = 0;
    let mut reads = 0;
    let mut calls = 0;
    while calls < 512 {
        let op = xtc::xtc_payload_step(
            action,
            b"\x00\x01aarch64-apple-darwin",
            &mut job,
            &mut bytes,
            &reply,
            &[],
        )
        .unwrap();
        calls += 1;
        if op == 0 {
            break;
        }
        action = 1;
        reply = [0; 8];
        reply[0] = job[1];
        bytes.truncate(job[7] as usize);
        let id = job[4];
        match op {
            1 => job.resize(job[3] as usize, 0),
            2 => {
                if id != 0 {
                    assert_eq!(spelling(&bytes, id), "m");
                    listing = children.iter();
                }
                reply[1] = 1;
            }
            3 => assert!(listing.next().is_none()),
            12 => {
                if let Some(name) = listing.next() {
                    let raw = if id == 0 {
                        name.to_owned()
                    } else if windows {
                        format!("m\\{name}")
                    } else {
                        format!("m/{name}")
                    };
                    reply[1] = 1;
                    reply[7] = bytes.len() as u64;
                    bytes.extend_from_slice(&(raw.len() as u32).to_le_bytes());
                    bytes.extend_from_slice(raw.as_bytes());
                }
            }
            4 => {
                let name = spelling(&bytes, id);
                let wanted = sorted.next().expect("unexpected stat");
                assert_eq!(
                    name.replace('\\', "/"),
                    wanted.to_str().unwrap(),
                    "seed {initial}, Windows {windows}, root {root:?}, children {children:?}"
                );
                stats += 1;
                reply[3] = match (windows, name == "m", reparse) {
                    (true, true, true) => 0x100000410,
                    (true, true, false) => 0x100000010,
                    (true, false, _) => 0x100000080,
                    (false, true, true) => 0xa000,
                    (false, true, false) => 0x4000,
                    (false, false, _) => 0x8000,
                };
            }
            8 => {
                assert_eq!(spelling(&bytes, id), expected[stats - 1].to_str().unwrap());
                reads += 1;
                // The next completion lends an empty file.
            }
            _ => panic!("seed {initial}: unexpected op {op}"),
        }
    }
    assert!(
        calls < 512 && sorted.next().is_none(),
        "seed {initial}: incomplete walk"
    );
    assert_eq!(reads + 1, stats);
    assert_eq!(job[11], reads as u64);
    assert_eq!(job[15], if reparse { 76 } else { 0 });
    assert_eq!(job[12], u64::from(!reparse));
    (stats, reads)
}

fn main() {
    let mut seed = 0x6c61736572;
    let mut total = (0, 0, 0, 0);
    for i in 0..8192 {
        let initial = seed;
        for windows in [false, true] {
            seed = initial;
            let (stats, reads) = tree(&mut seed, windows, false);
            total.0 += 1;
            total.1 += stats;
            total.2 += reads;
            if i % 64 == 0 {
                tree(&mut seed, windows, true);
                total.3 += 1;
            }
        }
    }
    assert!(total.1 >= 1_000_000);
    println!(
        "{{\"trees\":{},\"stats\":{},\"reads\":{},\"link_refusals\":{}}}",
        total.0, total.1, total.2, total.3
    );
}
