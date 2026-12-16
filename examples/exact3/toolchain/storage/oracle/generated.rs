// Compose raw Unix components, protocol schemes and JSON path pairs. Keep
// the deterministic iteration and raw bytes in the first mismatch message.
use super::*;
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn choose<'a>(&mut self, choices: &[&'a [u8]]) -> &'a [u8] {
        choices[self.next() % choices.len()]
    }
}
fn path(b: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(b))
}
const SEED: u64 = 0x6578616374706174;
pub fn run() {
    let mut rng = Rng(SEED);
    let mut raw = Vec::new();
    let mut other = Vec::new();
    let mut dst = Vec::new();
    let mut paths = 0;
    let mut totals = [[0u64; 2]; 5];
    let dir = Path::new("generated-tree");
    if dir.exists() {
        fs::remove_dir_all(dir).unwrap()
    }
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::write(dir.join("a/data"), b"abcd").unwrap();
    fs::write(dir.join("x"), b"").unwrap();
    symlink("a", dir.join("jump")).unwrap();
    let root = local::directory(local::CWD, dir).unwrap();
    let trials = if std::env::args().nth(2).as_deref() == Some("focused") { 2048 } else { 1_000_000usize };
    for i in 0..trials {
        raw.clear();
        raw.extend_from_slice(rng.choose(&[
            b"a", b"Z", b"https", b"ssh+", b"", b".", b"1", b"+", b"linux",
        ]));
        for _ in 0..rng.next() % 12 {
            raw.extend_from_slice(rng.choose(&[
                b"x",
                b".",
                b"2",
                b"-",
                b"+",
                b"/",
                b":",
                b"%",
                b"\n",
                b"\0",
                "π".as_bytes(),
            ]))
        }
        raw.extend_from_slice(rng.choose(&[b"://", b"://", b":/", b"//", b":://", b"://x\n", b""]));
        let mut table = resolver::Locations::default();
        let name = &(rng.0.to_le_bytes())[..i % 9];
        let id = (rng.0, rng.0.rotate_left(19));
        table.push(path(&raw), i % 2 == 0, id.0, id.1);
        table.push(path(name), i % 2 != 0, id.1, id.0);
        assert_eq!(table.path(0).as_os_str().as_bytes(), raw, "raw path {i}");
        assert_eq!(table.path(1).as_os_str().as_bytes(), name, "name {i}");
        let ids = if i % 2 == 0 {
            [1, id.0, id.1, 0, 0, 0]
        } else {
            [0, 0, 0, 1, id.1, id.0]
        };
        assert_eq!(table.seen, ids, "saved identity {i}");
        let split = i % 4 * 2;
        let mut row = [99; 8];
        let mut pairs = [99; 6];
        assert!(xtc::xtc_place_chain(i%2==0, id.0, id.1, 8, &ids[..split], &ids[split..], &mut row, &mut pairs).unwrap());
        assert_eq!(row, [(i%2==0) as u64,id.0,id.1,0,8,(split/2) as u64,8+split as u64,(3-split/2) as u64]);
        assert_eq!(pairs, ids);
        let valid = std::str::from_utf8(&raw).unwrap();
        let expected = local::located(valid);
        assert_eq!(
            xtc::xtc_local_located(&raw).unwrap(),
            expected,
            "scheme {i}: {raw:?}"
        );
        totals[0][expected as usize] += 1;
        if i % 3 != 0 {
            raw.push((i / 3) as u8)
        }
        let trust = i % 5 == 0;
        let origin = local::require_origin(path(&raw), trust)
            .err()
            .map(|e| (e.code, e.reason, e.remedy));
        let allowed = xtc::xtc_local_require_origin(&raw, cfg!(debug_assertions), trust).unwrap();
        let k = (!allowed).then(|| {
            (
                "toolchain.origin-invalid",
                driver::reason(13, path(&raw), "", 0),
                None,
            )
        });
        assert_eq!(k, origin, "origin {i}: {raw:?}");
        totals[1][allowed as usize] += 1;
        other.clear();
        for _ in 0..rng.next() % 10 {
            other.extend_from_slice(rng.choose(&[
                b"\t",
                b"\n",
                b"\r",
                b"\"",
                b"\\",
                b"/",
                b"cache",
                b" ",
                b"\0",
                b"\xff",
                "λ".as_bytes(),
            ]));
        }
        let record = extra::reference_record(path(&raw), path(&other));
        dst.resize(
            xtc::xtc_local_record_bound(&raw, &other).unwrap() as usize,
            0,
        );
        let n = xtc::xtc_local_record(&raw, &other, &mut dst).unwrap();
        let actual = (n >= 0).then(|| std::str::from_utf8(&dst[..n as usize]).unwrap());
        assert_eq!(actual, record.as_deref(), "record {i}: {raw:?} {other:?}");
        if let Some(ref s) = record {
            assert!(xtc::xtc_local_checked(&raw, &other, s.as_bytes(), &mut dst).unwrap());
        }
        totals[2][record.is_some() as usize] += 1;
        raw.clear();
        for _ in 0..rng.next() % 7 {
            raw.extend_from_slice(rng.choose(&[
                b"a/", b"//", b"./", b"../", b"jump/", b"x/", b"void/", b"a/./", b"a//", b".../",
                b"\0/",
            ]));
        }
        raw.extend_from_slice(rng.choose(&[
            b"x", b"data", b"", b"a/data", b"a", b"..", b".", b"jump", b"x/", b"d\0d", b".x",
        ]));
        if i % 4 == 0 {
            raw.push((i / 4) as u8)
        }
        let path = path(&raw);
        component_steps(i, path);
        paths += 1;
        let limit = (rng.next() % 7) as u64;
        let view = |r: Result<Option<Vec<u8>>>| r.map_err(|e| (e.code, e.reason, e.remedy));
        for kind in [0, 1] {
            let stock = if kind == 0 {
                local::read_confined_optional(&root, path, limit, "invalid")
            } else {
                local::read_confined(&root, path, limit, "unavailable", "invalid").map(Some)
            };
            let actual = driver::drive(
                &root,
                path,
                kind,
                limit,
                if kind == 0 {
                    "toolchain.io"
                } else {
                    "unavailable"
                },
                "invalid",
                |_, _| {},
            )
            .map(|x| x.map(|r| r.bytes));
            totals[3 + kind as usize][stock.is_ok() as usize] += 1;
            assert_eq!(
                view(actual),
                view(stock),
                "read {i}, kind {kind}, limit {limit}: {raw:?}"
            );
        }
    }
    fs::remove_dir_all(dir).unwrap();
    println!("{}", json!({"seed":SEED,"entry":"locations","ok":trials,"refused":0}));
    println!(
        "{}",
        json!({"seed":SEED,"entry":"components","ok":paths,"refused":0})
    );
    for (entry, [refused, ok]) in [
        "located",
        "require_origin",
        "record",
        "read_confined_optional",
        "read_confined",
    ]
    .into_iter()
    .zip(totals)
    {
        assert!(refused > 0 && ok > 0);
        println!(
            "{}",
            json!({"seed":SEED,"entry":entry,"ok":ok,"refused":refused})
        );
    }
}

// No symlinks or existing ancestors in this model. The independent
// oracle is the component iterator and PathBuf::push used by entered.
// Compare the actual bytes requested at both host operations.
fn component_steps(i: usize, spelling: &Path) {
    let input = spelling.as_os_str().as_bytes();
    let mut parts = spelling.iter();
    let mut prefix = std::path::PathBuf::new();
    let mut j = [0; 12];
    let mut reply = [0; 4];
    let mut action = 0;
    let mut at = vec![];
    let mut stack = vec![];
    let mut ids = vec![];
    loop {
        let op =
            xtc::xtc_entered_step(action, input, &mut j, &mut at, &mut stack, &mut ids, &reply)
                .unwrap();
        if op == 0 {
            break;
        }
        action = 1;
        reply = [j[1], 2, 0, 0];
        match op {
            1 => {
                at.resize(at.len().max(j[8] as usize), 0);
                stack.resize(stack.len().max(j[9] as usize), 0);
                ids.resize(ids.len().max(j[10] as usize), 0);
                reply[1] = 0;
            }
            2 => assert_eq!(
                &at[..j[3] as usize],
                prefix.as_os_str().as_bytes(),
                "identity {i}: {input:?}"
            ),
            3 => {
                prefix.push(
                    parts
                        .next()
                        .unwrap_or_else(|| panic!("extra part {i}: {input:?}")),
                );
                assert_eq!(
                    &at[..j[7] as usize],
                    prefix.as_os_str().as_bytes(),
                    "read_link {i}: {input:?}"
                );
            }
            _ => panic!("invalid request {op}, {i}: {input:?}"),
        }
    }
    assert_eq!(j[2], 0, "status {i}: {input:?}");
    assert!(parts.next().is_none(), "missing part {i}: {input:?}");
}
