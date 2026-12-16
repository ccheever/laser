// R12 probe: compare stock exact_fs with the K adapter on public string
// inputs of 2^32 bytes. Each input is a read-only mapping of one 8 MiB
// block repeated (the first block may differ), so the inputs commit few
// pages. Rust builds its own multi-GiB answers, so a run needs about
// 30 GB of memory and ten minutes. Exits 1 when any entry differs.
// `./check.sh oversize` runs it; the default check does not (BLOCKERS.md).
use exact_grants::GrantSet;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn digest_of(s: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    format!("len {} hash {:x}", s.len(), h.finish())
}

fn show<T: std::fmt::Debug>(r: std::thread::Result<T>) -> String {
    match r {
        Ok(v) => {
            let d = format!("{v:?}");
            if d.len() > 200 {
                digest_of(&d)
            } else {
                d
            }
        }
        Err(e) => format!(
            "PANIC {}",
            (e.downcast_ref::<String>().cloned())
                .or(e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default()
        ),
    }
}

fn map(block: &[u8], first: &[u8], size: usize) -> &'static str {
    const BLOCK: usize = 8 << 20;
    let mut body = block.repeat(BLOCK / block.len());
    let mut file = tempfile::tempfile().unwrap();
    file.write_all(&body).unwrap();
    body[..first.len()].copy_from_slice(first);
    let mut head = tempfile::tempfile().unwrap();
    head.write_all(&body).unwrap();
    let total = size.div_ceil(BLOCK) * BLOCK;
    unsafe {
        let start = libc::mmap(
            std::ptr::null_mut(),
            total,
            libc::PROT_NONE,
            libc::MAP_ANON | libc::MAP_PRIVATE,
            -1,
            0,
        );
        assert_ne!(start, libc::MAP_FAILED);
        for at in (0..total).step_by(BLOCK) {
            let ptr = start.cast::<u8>().add(at).cast();
            let fd = if at == 0 { head.as_raw_fd() } else { file.as_raw_fd() };
            let flags = libc::MAP_PRIVATE | libc::MAP_FIXED;
            assert_eq!(libc::mmap(ptr, BLOCK, libc::PROT_READ, flags, fd, 0), ptr);
        }
        // The mappings outlive the files' descriptors; keep both open.
        std::mem::forget(file);
        std::mem::forget(head);
        std::str::from_utf8_unchecked(std::slice::from_raw_parts(start.cast(), size))
    }
}

macro_rules! both {
    ($tally:expr, $name:expr, $s:expr, |$x:ident| $body:expr) => {{
        let r = {
            use exact_fs as $x;
            show(catch_unwind(AssertUnwindSafe(|| $body)))
        };
        let k = {
            use adapter as $x;
            show(catch_unwind(AssertUnwindSafe(|| $body)))
        };
        let same = r == k;
        $tally[usize::from(!same)] += 1;
        println!(
            "{} {} {}\n  rust {}\n  k    {}",
            if same { "SAME" } else { "DIFF" },
            $name,
            $s.len(),
            r,
            k
        );
    }};
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally = [0u32; 2];
    let n = 1usize << 32;
    let g0 = GrantSet::none();
    let groot = GrantSet::parse("fs.read /\nfs.write /").unwrap();
    for (label, block, first) in [
        ("slash", &b"/"[..], &b"/"[..]),
        ("name", &b"a"[..], &b"/tmp/"[..]),
        ("app", &b"a"[..], &b"app:/"[..]),
    ] {
        let s = map(block, first, n);
        println!("== {label} {n}");
        both!(tally, "normalize", s, |x| x::normalize(s).map(|p| p.into_os_string().len()));
        both!(tally, "is_known_folder", s, |x| x::is_known_folder(s));
        both!(tally, "open_read none", s, |x| x::fs::open_read(&g0, None, None, s).map(|_| ()));
        both!(tally, "open_read root", s, |x| x::fs::open_read(&groot, None, None, s).map(|_| ()));
        both!(tally, "run stat none", s, |x| x::fs::run(&g0, None, x::FsOp::Stat, s, None, None).map(|_| ()));
        both!(tally, "run stat root", s, |x| x::fs::run(&groot, None, x::FsOp::Stat, s, None, None).map(|_| ()));
        both!(tally, "run realpath root", s, |x| x::fs::run(&groot, None, x::FsOp::Realpath, s, None, None).map(|_| ()));
        both!(tally, "resolve_sqlite", s, |x| x::resolve_sqlite(&groot, None, s));
        both!(tally, "resolve_known_folder", s, |x| x::FsRoots::default().resolve_known_folder(s));
        both!(tally, "lock unlock", s, |x| x::LockTable::new().unlock(s));
        both!(tally, "lock take", s, |x| x::LockTable::new().take(s).is_some());
        both!(tally, "digest", s, |x| x::fs_more::digest(std::fs::File::open("/dev/null").unwrap(), s));
    }
    println!("oversize same {} differ {}", tally[0], tally[1]);
    std::process::exit(i32::from(tally[1] != 0));
}
