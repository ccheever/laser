//! Link the real K libraries, shortening only a successful reply in this probe.
//! A Rust fallback can reproduce the normal answer but cannot see the marker.
use contract::{CompileError, MAX_DIAGNOSTICS};
use std::sync::atomic::{AtomicUsize, Ordering};

extern crate self as cli_k;
#[path = "abi/cap.rs"]
mod cap;
mod diff;
#[path = "abi/diff.rs"]
mod lines;
mod original;
mod probe_diff;
mod probe_excerpt;
#[path = "abi/excerpt.rs"]
mod quote;

static REPLIES: AtomicUsize = AtomicUsize::new(0);

fn mark(n: i64) -> i64 {
    if n <= 0 {
        return n; // Effect requests and short loans must reach the adapter unchanged.
    }
    REPLIES.fetch_add(1, Ordering::Relaxed);
    n - 1
}

fn cli_quoted(s: &[u8], line: u32, col: u32, end: u32, dst: &mut [u8]) -> Option<i64> {
    quote::cli_quoted(s, line, col, end, dst).ok().map(mark)
}

fn cli_excerpt(
    file: bool,
    line: u32,
    col: u32,
    end: u32,
    phase: u32,
    s: &[u8],
    dst: &mut [u8],
) -> Option<i64> {
    quote::cli_excerpt(file, line, col, end, phase, s, dst)
        .ok()
        .map(mark)
}

fn cli_unified(
    path: &[u8],
    a: &[u8],
    b: &[u8],
    words: &mut [u32],
    dst: &mut [u8],
    need: &mut [u64],
) -> Option<i64> {
    lines::cli_unified(path, a, b, words, dst, need)
        .ok()
        .map(mark)
}

fn cli_cap_diagnostics(
    buf: &[u8],
    rows: &[u32],
    slots: &mut [u32],
    indices: &mut [u32],
) -> Option<i64> {
    cap::cli_cap_diagnostics(buf, rows, slots, indices)
        .ok()
        .map(mark)
}

fn skip() -> bool {
    std::env::args().nth(2).as_deref() == Some("skip")
}

fn overlay(_: &std::path::Path) -> Option<String> {
    Some("overlay".into())
}

fn main() {
    let file = std::path::Path::new("flow.contract");
    std::fs::write(file, "disk\n").unwrap();
    let mut error = CompileError {
        pass: "syntax",
        id: "syntax".into(),
        message: "first".into(),
        span: Default::default(),
        file: Some(file.into()),
        related: Box::new([]),
    };
    error.span.line = 1;
    error.span.col = 1;
    error.span.end_col = 2;
    let mut second = error.clone();
    second.message = "second".into();
    let list = vec![error.clone(), second];
    let name = std::env::args().nth(1).unwrap();
    macro_rules! check {
        ($adapter:expr, $reference:expr) => {{
            let actual = $adapter;
            let mut expected = $reference;
            let replies = REPLIES.load(Ordering::Relaxed);
            if actual == expected {
                println!("unmarked {name} {replies}");
                std::process::exit(7);
            }
            // These fixtures end in ASCII or a whole diagnostic.
            expected.pop().unwrap();
            assert_eq!(actual, expected);
            assert_eq!(replies, 1);
        }};
    }
    match name.as_str() {
        "excerpt" => check!(probe_excerpt::excerpt(&error), contract::excerpt(&error)),
        "excerpt_with" => check!(
            probe_excerpt::excerpt_with(&error, overlay),
            original::excerpt_with(&error, overlay)
        ),
        "quoted" => check!(
            probe_excerpt::quoted("disk", 1, 1, 2),
            original::quoted("disk", 1, 1, 2)
        ),
        "cap_diagnostics" => check!(
            probe_excerpt::cap_diagnostics(list.clone()),
            contract::cap_diagnostics(list)
        ),
        "unified" => check!(
            probe_diff::unified("x", "a", "b"),
            diff::unified("x", "a", "b")
        ),
        _ => panic!("missing probe for {name}"),
    }
}

#[path = "abi/wide.rs"]
mod wide;

fn cli_wide_quote(
    q: &mut [u64],
    s: &[u8],
    n: u64,
    direct: bool,
    line: u32,
    col: u32,
    end: u32,
    dst: &mut [u8],
) -> Option<i64> {
    wide::cli_wide_quote(q, s, n, direct, line, col, end, dst)
        .ok()
        .map(mark)
}

fn cli_wide_cap(
    q: &mut [u64],
    n: u64,
    slot: u64,
    tags: &[u64],
    a: &[u8],
    b: &[u8],
    na: u64,
    nb: u64,
) -> Option<u32> {
    let reply = wide::cli_wide_cap(q, n, slot, tags, a, b, na, nb).ok()?;
    if reply == 1 && q[7] == 2 {
        REPLIES.fetch_add(1, Ordering::Relaxed);
        return Some(2);
    }
    Some(reply)
}

fn cli_wide_diff(
    s: &mut [u64],
    r: &[u64],
    a: &[u8],
    b: &[u8],
    p: &[u8],
    na: u64,
    nb: u64,
    np: u64,
    dst: &mut [u8],
) -> Option<i64> {
    let writing_lines = s[0] == 42;
    let n = wide::cli_wide_diff(s, r, a, b, p, na, nb, np, dst).ok()?;
    // The probe's last output page ends in the missing-newline marker.
    Some(if writing_lines && s[0] == 32 && n > 0 {
        mark(n)
    } else {
        n
    })
}
