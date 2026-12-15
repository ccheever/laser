// Exercises original private names methods in a test-only scratch copy.
#[test]
fn fh_core_names_vectors() {
    use std::io::{Error, ErrorKind, Write};
    use std::os::unix::ffi::OsStrExt;
    use std::sync::atomic::Ordering;
    let mut out = fs::File::create(std::env::var_os("FH_NAMES_TRACE").unwrap()).unwrap();
    let tag = |kind| match kind {
        ErrorKind::PermissionDenied => 5,
        ErrorKind::StorageFull => 3,
        _ => 4,
    };
    let encode = |s: &[u8]| s.iter().map(|b| format!("{b:02x}")).collect::<String>();
    for leaf in [
        "",
        ".",
        "..",
        "/",
        "///",
        "a//.//..",
        "a//.",
        "./a",
        ".foo",
        "..foo",
        ".name.ext",
        "a//b.c.",
        "x/y/z///.",
        "a.b///",
        "a././.",
        "a..",
        "...",
        ".d/..f",
        "././.",
        "x/./foo.",
        "..x.",
        "...foo",
        ".x/../a",
        "a.b/..foo/.",
        "a/.b/c",
        "selector",
        "l34",
        "0",
        "0123456789abcdef0123456789abcdef",
        "路径/一.二",
        r"a\b",
    ] {
        let path = Path::new(leaf);
        let ext = path.with_extension("stage");
        writeln!(
            out,
            "stage :{} :{}",
            encode(leaf.as_bytes()),
            encode(ext.as_os_str().as_bytes())
        )
        .unwrap();
    }
    let mut seed = 0x1247_5361_1963_3125u64;
    for _ in 0..64 {
        let mut raw = Vec::new();
        for _ in 0..(seed % 25 + 1) {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            raw.push(b"m12...//\xff"[(seed >> 32) as usize % 9]);
        }
        let ext = Path::new(std::ffi::OsStr::from_bytes(&raw)).with_extension("stage");
        writeln!(
            out,
            "stage :{} :{}",
            encode(&raw),
            encode(ext.as_os_str().as_bytes())
        )
        .unwrap();
    }
    let hex = "0123456789abcdef0123456789abcdef";
    for parent in ["parent", hex] {
        for leaf in [
            "0",
            "1",
            "m",
            "m0",
            "m1",
            "m+1",
            "m+",
            "m000",
            "m4294967295",
            "m4294967296",
            "m-1",
            "l",
            "l0",
            "l03",
            "l+1",
            "l1",
            "l4294967295",
            "l4294967296",
            "r7",
            "r01",
            "r+7",
            "r42",
            "r4294967296",
            "r12.stage",
            "selector",
            "selector.stage",
            "selector2",
            "urandom",
            "uran",
            "0123456789abcdef0123456789abcdeF",
            hex,
            "00000000000000000000000000000000",
            "m123x",
            "é",
        ]
        .iter()
        .map(|s| s.as_bytes())
        .chain([&[0xff, 0x80][..]])
        {
            let path = Path::new(parent).join(std::ffi::OsStr::from_bytes(leaf));
            take_work();
            tally(&path, Op::Open);
            let w = take_work();
            let class = w.by.iter().position(|c| c.opens == 1).unwrap();
            writeln!(
                out,
                "class {} {} {class}",
                encode(leaf),
                encode(parent.as_bytes())
            )
            .unwrap();
        }
    }
    for bytes in [0, 1, 4096, usize::MAX] {
        take_work();
        for (i, op) in [
            Op::Open,
            Op::Read(bytes),
            Op::Length,
            Op::Listing,
            Op::Create,
            Op::Unlink,
        ]
        .into_iter()
        .enumerate()
        {
            tally(Path::new("selector"), op);
            tally(Path::new("selector"), op);
            let c = take_work().by[1];
            writeln!(
                out,
                "tally {i} {bytes} {} {} {} {} {} {} {}",
                c.opens, c.reads, c.read_bytes, c.lengths, c.listings, c.creates, c.unlinks
            )
            .unwrap();
        }
    }
    for seed in [
        1,
        2,
        3,
        17,
        0x6178024658930e32,
        0x61c8864680b583eb,
        u64::MAX - 1,
        u64::MAX,
    ] {
        let mut n = Names::default();
        n.draws.store(seed, Ordering::Relaxed);
        let v = n.draw().unwrap();
        writeln!(
            out,
            "draw {seed} {} {} {}",
            v as u64,
            (v >> 64) as u64,
            n.draws.load(Ordering::Relaxed)
        )
        .unwrap();
    }
    for bits in 0..16 {
        for op in 0..6 {
            for k in 0..4 {
                let mut n = Names::default();
                if bits & 1 != 0 {
                    n.arm();
                }
                if bits & 2 != 0 {
                    n.failed = Some((ErrorKind::StorageFull, "first".into()));
                }
                if bits & 4 != 0 {
                    n.stopped = Some(FileError::Host("stop".into()));
                }
                n.at_limit = bits & 8 != 0;
                n.made.push("made".into());
                let err = match k {
                    0 => Error::other("second"),
                    1 => Error::new(ErrorKind::PermissionDenied, "second"),
                    2 => ErrorKind::StorageFull.into(),
                    _ => Error::from_raw_os_error(rustix::io::Errno::MFILE.raw_os_error()),
                };
                let kind = tag(err.kind());
                let mut refused = false;
                match op {
                    0 => refused = n.begin().is_err(),
                    1 => n.arm(),
                    2 => n.fail(&err),
                    3 => {
                        let _: io::Result<()> = n.latch(|_| Err(err));
                    }
                    4 => {
                        let _: io::Result<()> = n.optionally(|_| Err(err));
                    }
                    5 => refused = n.check().is_err(),
                    _ => unreachable!(),
                }
                let first = n.failed.as_ref().map_or(0, |p| tag(p.0));
                let stop = n.check().err().map_or(0, |e| tag(e.kind()));
                writeln!(
                    out,
                    "latch {bits} {op} {kind} {} {} {first} {stop} {} {}",
                    u8::from(k == 3),
                    u8::from(n.armed()),
                    n.made.len(),
                    u8::from(refused)
                )
                .unwrap();
            }
        }
    }
}

#[test]
fn fh_core_publication_vectors() {
    use std::io::{ErrorKind, Write};
    let mut out = fs::File::create(std::env::var_os("FH_PUBLISH_TRACE").unwrap()).unwrap();
    let rank = |kind| match kind {
        ErrorKind::PermissionDenied => 5,
        ErrorKind::StorageFull => 3,
        _ => 4,
    };
    for stale in [false, true] {
        for armed in [false, true] {
            for size in [0, 3] {
                for err in [ErrorKind::StorageFull, ErrorKind::PermissionDenied] {
                    for fail in 0..=6 + usize::from(stale) {
                        let tmp = tempfile::tempdir().unwrap();
                        let to = tmp.path().join("selector");
                        if stale {
                            fs::write(to.with_extension("stage"), b"old").unwrap();
                        }
                        let mut n = Names::default();
                        if armed {
                            n.arm();
                        }
                        let mut i = 0;
                        n.inject(move |_| {
                            i += 1;
                            (i == fail).then_some(err)
                        });
                        let answer = n.bytes(&to, &b"new"[..size]);
                        let result = answer.err().map_or(0, |e| rank(e.kind()));
                        let stopped = n.check().err().map_or(0, |e| rank(e.kind()));
                        let failed = n.failed.as_ref().map_or(0, |p| rank(p.0));
                        let events = n.events.borrow();
                        let mut ops = [0u32; 7];
                        for (slot, event) in ops.iter_mut().zip(events.iter()) {
                            *slot = match event {
                                NativeOp::Exists(_) => 5,
                                NativeOp::Unlink(_) => 9,
                                NativeOp::Create(..) => 2,
                                NativeOp::Write(_, at, b) => {
                                    assert_eq!((*at, b.len()), (0, size));
                                    13
                                }
                                NativeOp::Sync(_) => 17,
                                NativeOp::Rename(..) => 11,
                                NativeOp::Directory(_) => 22,
                                _ => panic!("{event:?}"),
                            };
                        }
                        write!(
                            out,
                            "publish {} {} {size} {} {fail} {result} {stopped} {failed} {} {}",
                            u8::from(stale),
                            u8::from(armed),
                            rank(err),
                            events.len(),
                            u8::from(to.exists())
                        )
                        .unwrap();
                        for op in ops {
                            write!(out, " {op}").unwrap();
                        }
                        writeln!(out).unwrap();
                    }
                }
            }
        }
    }
}
