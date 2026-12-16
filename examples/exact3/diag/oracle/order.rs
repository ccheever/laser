use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};
mod k {
    include!(env!("BINDINGS"));
}
fn add(x: &mut Vec<u8>, v: &[u8]) {
    x.extend((v.len() as u32).to_le_bytes());
    x.extend(v);
}
fn main() {
    let mut state = 0x8d29f38a74b517fbu64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize
    };
    let pieces: &[&[u8]] = &[
        b"lib.rs",
        b"src",
        b"src.b",
        b"src-",
        b"src0",
        b"x",
        b"x.y",
        b"x-y",
        b"x0",
        b"\x01a",
        b"\\",
        b"a\\b",
        b"bad\xff",
        b"\xfe",
        b"\xf0\x90\x80",
        b"\xed\xa0",
        b"\xc2\x80",
        b"\xee\x80\x80",
        "雪".as_bytes(),
    ];
    let mut dst = vec![0; 8192];
    let mut pool = vec![0; 8192];
    let mut nodes = vec![0; 2048];
    let mut cases = 0;
    for n in 0..1_000_000 {
        let mut paths = vec![];
        let mut data = vec![];
        let mut wire = vec![];
        let mut requests = vec![0];
        let mut expected = vec![];
        let prefix = &pieces[next() % pieces.len()];
        for i in 0..(next() % 12 + 1) {
            let mut file = vec![];
            for j in 0..(next() % 4 + 1) {
                if j != 0 {
                    file.push(47);
                }
                file.extend_from_slice(pieces[next() % pieces.len()]);
            }
            file.push(b'a' + (i as u8));
            let content = (next() as u32).to_le_bytes();
            add(&mut wire, &file);
            add(&mut wire, &content);
            let basename = file.rsplit(|b| *b == 47).next().unwrap();
            let kind = 1 + (next() % 2) as u8;
            requests.push(kind);
            add(&mut requests, basename);
            expected.push(kind);
            add(&mut expected, &[&prefix[..], b"/", basename].concat());
            paths.push((file, content));
        }
        paths.sort_by(|a, b| {
            Path::new(OsStr::from_bytes(&a.0)).cmp(Path::new(OsStr::from_bytes(&b.0)))
        });
        for (file, content) in paths {
            add(
                &mut data,
                String::from_utf8_lossy(&file).replace('\\', "/").as_bytes(),
            );
            add(&mut data, &content);
        }
        for (op, s, extra, want) in [
            (21, &wire, &[][..], &data),
            (25, &requests, &prefix[..], &expected),
        ] {
            let size = k::dg_run(op, s, extra, &mut nodes, &mut pool, &mut dst).unwrap();
            assert_eq!(size, want.len() as u64, "sample {n} op {op} {s:?}");
            assert_eq!(&dst[..size as usize], want, "sample {n} op {op} {s:?}");
        }
        cases += 1;
    }
    println!("{cases} raw fixture orders and directory replies matched");
}
