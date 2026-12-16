// The test-only binding records a successful publication after the native
// call. Consume it before the separate direct comparison can replace it.
use crate::{resolved_use::ffi, tests_json};
use contract_syntax::{PropertyDecl, TestDecl};

use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static PLAIN: AtomicUsize = AtomicUsize::new(0);
static AUTHORED: AtomicUsize = AtomicUsize::new(0);
pub fn counts() -> (usize, usize) {
    (PLAIN.load(Relaxed), AUTHORED.load(Relaxed))
}

pub fn check(t: &[TestDecl], a: Option<&[PropertyDecl]>) -> String {
    let want = match a {
        None => reference::tests_json(t),
        Some(props) => reference::authored_json(t, props),
    };
    ffi::take_publication();
    let answer = match a {
        None => tests_json::tests_json(t),
        Some(props) => tests_json::authored_json(t, props),
    };
    let kind = if a.is_some() {
        "authored_json"
    } else {
        "tests_json"
    };
    assert_eq!(
        ffi::take_publication(),
        Some((kind, answer.as_ptr() as usize, answer.len())),
        "missing K publication for {kind}"
    );
    assert_eq!(answer, want, "adapter {kind} {t:?} {a:?}");

    let mut s = tests_json::store::Store::default();
    let root = s.list(t);
    let mut dst = vec![0; want.len()];
    let n = match a {
        None => ffi::cli_tests_json(root, &s.bytes, &s.edges, &s.rows, &s.cells, &mut dst),
        Some(props) => ffi::cli_authored_json(
            root,
            s.list(props),
            &s.bytes,
            &s.edges,
            &s.rows,
            &s.cells,
            &mut dst,
        ),
    };
    assert_eq!(n, Ok(want.len() as i64), "direct {kind} {t:?} {a:?}");
    assert_eq!(dst, want.as_bytes(), "direct {kind} {t:?} {a:?}");
    let counter = if a.is_some() { &AUTHORED } else { &PLAIN };
    counter.fetch_add(1, Relaxed);
    want
}
