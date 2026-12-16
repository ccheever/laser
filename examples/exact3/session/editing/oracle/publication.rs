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
    let entry = dir.path().canonicalize().unwrap().join("app.contract");
    let other = entry.with_file_name("other.contract");
    mapped_cases(&entry, &other, &sources);
    for candidate in [&entry, &other] {
        let edit = Edit {
            path: candidate.clone(),
            before: String::new(),
            after: "αβ\r\nÉditions\nfin".to_owned(),
            diff: vec![],
            at: Span::point(1, 1),
            cut: 0..0,
            argument_replacement: None,
            declaration: None,
            entry: entry.clone(),
            overlays: vec![],
            sources: sources.clone(),
        };
        for file in [Some(&entry), Some(&other), None] {
            for (line, col, end_col) in [
                (0, 1, 1),
                (1, 0, 1),
                (1, 1, 0),
                (1, 1, 5),
                (2, 1, 6),
                (2, 3, 7),
                (3, 2, 12),
                (90, 1, 2),
            ] {
                let mut span = Span::point(line, col);
                span.end_col = end_col;
                let error = contract::CompileError {
                    pass: "parse",
                    id: "syntax".into(),
                    message: "message".into(),
                    span,
                    file: file.map(|p| p.clone().into_boxed_path()),
                    related: Box::default(),
                };
                let result = edit
                    .compile_range(&error)
                    .map(|r| (r.file, r.start, r.end, r.line, r.column));
                let key = |path: &PathBuf| path.file_name().unwrap().to_str().unwrap().to_owned();
                let public = file.and_then(|path| sources.name_at(path));
                let original = public.and_then(|name| sources.text(name));
                println!(
                    "{}",
                    json!([
                        "compile_range",
                        key(candidate),
                        file.map(key),
                        edit.after,
                        original,
                        line,
                        col,
                        end_col,
                        result
                    ])
                );
            }
        }
    }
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

#[cfg(adapted)]
mod original {
    use super::*;
    include!("edit_item.rs");
    include!("stock_publication.rs");
    pub(super) fn mirror(src: &super::Edit) -> Edit {
        Edit {
            path: src.path.clone(),
            before: src.before.clone(),
            after: src.after.clone(),
            diff: vec![],
            at: src.at,
            cut: src.cut.clone(),
            argument_replacement: None,
            declaration: None,
            entry: src.entry.clone(),
            overlays: src.overlays.clone(),
            sources: src.sources.clone(),
        }
    }
    pub(super) fn request(edit: &Edit, mapped: bool) -> (PathBuf, Vec<(PathBuf, String)>) {
        compile(edit, mapped, |entry, texts| Ok((entry.to_owned(), texts))).unwrap()
    }
}

#[cfg(adapted)]
pub fn generated() -> usize {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("app.contract"),
        "component App\n  view\n    text \"A\"\n",
    )
    .unwrap();
    let mut edit = Edit {
        path: "app.contract".into(),
        entry: "app.contract".into(),
        before: "aγz".into(),
        after: "a!z".into(),
        diff: Vec::new(),
        at: Span::point(1, 1),
        cut: 1..3,
        argument_replacement: None,
        declaration: None,
        overlays: vec![],
        sources: Sources::read(dir.path()).unwrap(),
    };
    let choices: &[&[u8]] = &[
        b"a",
        b"/",
        b"//",
        b"/./",
        b"x",
        b"../",
        b"view.contract",
        b".",
        b".//",
        b"",
        b"\xff",
        b"\x80",
        b"\x00",
        b"\xe2\x82",
        b"\xf1\x80",
        b"\x80\x80",
        b"app.contract",
        b"\n",
        b"\\",
        b"\xc3\xa9",
    ];
    let mut seed = 0x5ca4c34d1u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 16) as usize
    };
    let mut count = 0;
    for _ in 0..1_000_000 {
        let root = &["/a", "/", "/a/./b", "a", "./a", "./", "a//b/.."][next() % 7];
        let mut path = Path::new(root).join("app.contract");
        let mut raw = Vec::new();
        for _ in 0..next() % 11 {
            raw.extend_from_slice(choices[next() % choices.len()]);
        }
        let query = Path::new(OsStr::from_bytes(&raw));
        edit.entry = path.clone();
        if next() % 4 != 0 {
            path = Path::new(root).join("dir").join("file");
            let mut file = bytes(&path).to_vec();
            file.extend_from_slice(&raw);
            path = Path::new(OsStr::from_bytes(&file)).into();
        }
        edit.path = path.clone();
        edit.overlays.clear();
        for i in 0..next() % 5 {
            edit.overlays.push((
                if next() % 3 == 0 {
                    query.to_owned()
                } else {
                    path.clone()
                },
                i.to_string(),
            ));
        }
        let stock = original::mirror(&edit);
        assert_eq!(
            edit.relative(query).map(bytes),
            stock.relative(query).map(bytes),
            "{root:?} {raw:?}"
        );
        let a = edit.place();
        let b = stock.place();
        assert_eq!(
            (a.file, a.was, a.start, a.end),
            (b.file, b.was, b.start, b.end),
            "{root:?} {raw:?}"
        );
        assert_eq!(edit.entry_only(), stock.entry_only(), "{root:?} {raw:?}");
        let mapped = next() % 2 != 0;
        let got = compile(&edit, mapped, |entry, texts| Ok((entry.to_owned(), texts))).unwrap();
        assert_eq!(got, original::request(&stock, mapped), "{root:?} {raw:?}");
        count += 1;
    }
    count
}

fn mapped_cases(entry: &Path, other: &Path, sources: &Sources) {
    let source = "component App\n  view\n    column testId=\"scale\" padding=\"space.md\"\n      text \"Label\" testId=\"dial\" color=\"ink\"\n";
    let good = "forma bound\ndials\n  accent: color = #111111\ntheme\n  ink = accent\n  space.md: length = 12px\n";
    let design = entry.with_extension("forma");
    std::fs::write(&design, good).unwrap();
    for after in [
        source,
        "component App\n  view\n    text \"A\"\n",
        "component App\n  view\n    column unknown=9 second=2\n",
    ] {
        let edit = Edit {
            path: entry.into(),
            before: String::new(),
            after: after.into(),
            diff: vec![],
            at: Span::point(1, 1),
            cut: 0..0,
            argument_replacement: None,
            declaration: None,
            entry: entry.into(),
            overlays: vec![(entry.into(), "invalid old source".into())],
            sources: sources.clone(),
        };
        for staged in [None, Some(good), Some("forma broken\ntheme\n  ink =\n")] {
            let overlay = staged.map(|text| (design.as_path(), text));
            for mode in 0..3 {
                let texts = vec![(entry.to_owned(), after.to_owned())];
                let reply = match mode {
                    0 => {
                        if staged.is_some() {
                            mapped_with_design(&edit, overlay)
                        } else {
                            mapped(&edit)
                        }
                    }
                    1 => {
                        if staged.is_some() {
                            mapped_source_with_design(entry, other.into(), texts, overlay)
                        } else {
                            mapped_source(entry, other.into(), texts)
                        }
                    }
                    _ => {
                        let mut session = contract::CompileSession::new();
                        session.set_contract_overlays(texts);
                        if let Some(text) = staged {
                            session.set_design_overlay(Some((design.clone(), text.into())));
                        }
                        mapped_source_in(&mut session, entry, other.into())
                    }
                };
                let result = match reply {
                    Ok(compiled) => {
                        let (_, map) = compiled
                            .plan::<(exact_plan::Plan, contract::SourceMap)>()
                            .unwrap();
                        let items = map
                            .compiled_sources()
                            .map(|(p, text)| (p.file_name().unwrap().to_string_lossy(), text))
                            .collect::<Vec<_>>();
                        json!([
                            "ok",
                            compiled.path.file_name().unwrap().to_string_lossy(),
                            items
                        ])
                    }
                    Err(e) => json!([
                        "error",
                        e.pass,
                        e.id,
                        e.message
                            .replace(entry.parent().unwrap().to_str().unwrap(), "<app>"),
                        e.span.line,
                        e.span.col,
                        e.span.end_col
                    ]),
                };
                println!("{}", json!(["dispatch", mode, after, staged, result]));
            }
        }
    }
    std::fs::remove_file(design).unwrap();
}
