#[cfg(adapted)]
use crate::ses_bindings as k;
use contract_syntax::{Attr, File, Node, Span};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
include!("fixture.rs");
#[cfg(not(adapted))]
include!("stock_calls.rs");
#[cfg(adapted)]
include!("call_projection.rs");

pub fn cases() {
    for count in [1, 3, 50, 400] {
        let source = fixture(count);
        let mut files = SourceFiles::new();
        let paths = if count == 3 {
            vec!["a", "b", "z"]
        } else {
            vec!["app.contract"]
        };
        for path in &paths {
            files.insert(
                path.into(),
                (&source, contract_syntax::parse(&source).unwrap()),
            );
        }
        let mut visits = 0;
        let calls = Calls::new(&files, || visits += 1);
        let mut rows = Vec::new();
        let mut queries = Vec::new();
        for (f, (path, (_, file))) in files.iter().enumerate() {
            for node in nodes(file) {
                if let Node::Use { span, args, .. } = node {
                    let n = rows.len() / 3 + 1;
                    rows.extend([f as u32, span.line, span.col]);
                    let (found, got) = calls.get(path, *span).unwrap();
                    assert_eq!(*span, found);
                    assert!(std::ptr::eq(args.as_slice(), got));
                    queries.extend([f as u32, span.line, span.col, n as u32]);
                }
            }
            for at in [Span::point(1, 1), Span::point(4, 8), Span::point(500, 7)] {
                assert!(calls.get(path, at).is_none());
                queries.extend([f as u32, at.line, at.col, 0]);
            }
        }
        assert_eq!(visits, rows.len() / 3);
        println!("{}", serde_json::json!(["calls", visits, rows, queries]));
    }
}
