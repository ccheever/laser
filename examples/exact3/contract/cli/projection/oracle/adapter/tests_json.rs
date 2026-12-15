#![allow(missing_docs, dead_code)]
use crate::resolved_use::ffi;
use contract_syntax::{PropertyDecl, TestDecl};

#[path = "store.rs"]
pub mod store;
use store::Store;

pub fn tests_json(tests: &[TestDecl]) -> String {
    render(tests, None)
}
pub fn authored_json(tests: &[TestDecl], properties: &[PropertyDecl]) -> String {
    render(tests, Some(properties))
}
fn render(tests: &[TestDecl], properties: Option<&[PropertyDecl]>) -> String {
    let mut s = Store::default();
    let t = s.list(tests);
    let a = properties.map(|items| s.list(items));
    // Start with space proportional to the borrowed records. This is
    // only a hint. Escapes and repeated child IDs can still force growth.
    let mut dst = vec![0; s.bytes.len() + 4 * s.rows.len() + 32];
    loop {
        let n = match a {
            Some(id) => {
                ffi::cli_authored_json(t, id, &s.bytes, &s.edges, &s.rows, &s.cells, &mut dst)
            }
            None => ffi::cli_tests_json(t, &s.bytes, &s.edges, &s.rows, &s.cells, &mut dst),
        }
        .unwrap();
        if n == -1 {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        assert!(n > 0 && n as usize <= dst.len(), "K JSON result {n}");
        dst.truncate(n as usize);
        return String::from_utf8(dst).unwrap();
    }
}
