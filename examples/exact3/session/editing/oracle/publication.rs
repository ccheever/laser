#[cfg(adapted)]
use crate::ses_bindings as k;
use contract_syntax::Span;
use exact_session::{authored::Sources, edit::Refusal};
use exact_session_host::selection::Place;
use serde_json::json;
use std::{
    ffi::OsStr,
    ops::Range,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};
include!("edit_item.rs");
#[cfg(not(adapted))]
include!("stock_publication.rs");
#[cfg(adapted)]
include!("publication_projection.rs");

fn bytes(path: &Path) -> &[u8] {
    path.as_os_str().as_bytes()
}

pub fn cases() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("app.contract"),
        "component App\n  view\n    text \"A\"\n",
    )
    .unwrap();
    let sources = Sources::read(dir.path()).unwrap();
    for (entry, path) in [
        ("/a/app.contract", &b"/a/app.contract"[..]),
        ("/a/app.contract", b"/a/./app.contract"),
        ("/a/app.contract", b"/a/component.contract"),
        ("/a/app.contract", b"/a/\xff.contract"),
        ("/a/app.contract", b"/a//./folder//data/./"),
        ("a/./b//app.contract", b"a/b/test.contract"),
        ("app.contract", b"./test.contract"),
        ("/app.contract", b"/other"),
        ("/a/app.contract", b"/a/"),
    ] {
        let path = Path::new(OsStr::from_bytes(path));
        let edit = Edit {
            path: path.to_owned(),
            before: "αwasβ".to_owned(),
            after: "αwillβ".to_owned(),
            diff: Vec::new(),
            at: Span::point(1, 3),
            cut: 2..5,
            argument_replacement: None,
            declaration: None,
            entry: entry.into(),
            overlays: Vec::new(),
            sources: sources.clone(),
        };
        let place = edit.place();
        let refusal = edit.entry_only().err().map(|e| e.message().to_string());
        println!(
            "{}",
            json!([
                "place",
                entry,
                bytes(path),
                edit.before,
                edit.after,
                edit.cut.start,
                edit.cut.end,
                place.file,
                place.start,
                place.end,
                place.was,
                refusal
            ])
        );
        for test in [
            path,
            Path::new("/elsewhere"),
            Path::new("x"),
            Path::new("/a"),
            Path::new("/ab/file"),
        ] {
            println!(
                "{}",
                json!([
                    "relative",
                    entry,
                    bytes(test),
                    edit.relative(test).map(bytes)
                ])
            );
        }
    }
    for mapped in [true, false] {
        for paths in [
            &[][..],
            &["/a/app.contract"],
            &["/a/other", "/a/other"],
            &[
                "/a/app.contract",
                "/a/x",
                "/a//./app.contract",
                "/a/y",
                "/a/app.contract",
            ],
        ] {
            let edit = Edit {
                path: "/a/app.contract".into(),
                entry: "/a/app.contract".into(),
                before: "a".into(),
                after: "b".into(),
                diff: vec![],
                at: Span::point(1, 1),
                cut: 0..1,
                argument_replacement: None,
                declaration: None,
                overlays: paths
                    .iter()
                    .enumerate()
                    .map(|(i, p)| (PathBuf::from(p), format!("old_{i}")))
                    .collect(),
                sources: sources.clone(),
            };
            let reply =
                compile(&edit, mapped, |entry, texts| Ok((entry.to_owned(), texts))).unwrap();
            println!(
                "{}",
                json!([
                    "overlay",
                    edit.entry,
                    edit.path,
                    edit.after,
                    edit.overlays,
                    mapped,
                    reply
                ])
            );
        }
    }
}
