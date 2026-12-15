#![allow(dead_code, unused_imports)]
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod edit;
#[cfg(typed)]
#[path = "file_host.rs"]
mod file;
#[cfg(not(typed))]
#[path = "original_file.rs"]
mod file;
mod model;
#[cfg(typed)]
mod parse;
#[cfg(typed)]
#[path = "host.rs"]
mod replace;
#[cfg(not(typed))]
#[path = "stock.rs"]
mod replace;
use exact_diag::{ids, revision, FileEdit, Replacement};
use model::Outcome;
use std::{
    fs,
    os::unix::{fs::symlink, net::UnixListener},
    path::Path,
};

fn edit(name: &str, bytes: &[u8], changes: &[(usize, usize, &str)]) -> FileEdit {
    FileEdit {
        file: name.to_string(),
        revision: revision(bytes),
        replacements: changes
            .iter()
            .map(|&(start, end, text)| Replacement {
                start,
                end,
                text: text.into(),
            })
            .collect(),
    }
}

fn main() {
    let root = Path::new("decision-fixture");
    let path = root.join("p");
    let mut results = vec![];
    let mut check = |kind: u32, bytes: &[u8], edits: &[FileEdit], dry: bool| {
        fs::create_dir(root).unwrap();
        let mut socket = None;
        match kind {
            0 | 8 => {
                fs::write(&path, bytes).unwrap();
                if kind == 8 {
                    fs::hard_link(&path, root.join("link")).unwrap();
                }
            }
            1 => fs::create_dir(&path).unwrap(),
            2 => symlink("missing", &path).unwrap(),
            3 => assert!(std::process::Command::new("mkfifo")
                .arg(&path)
                .status()
                .unwrap()
                .success()),
            4 => socket = Some(UnixListener::bind(&path).unwrap()),
            9 => {}
            _ => unreachable!(),
        }
        let refs: Vec<_> = edits.iter().collect();
        let err = if kind == 9 { 1 } else { 0 };
        let links = if kind == 8 { 2 } else { 1 };
        let ty = if kind >= 8 { 0 } else { kind };
        let outcome = file::decide(&path, &refs, dry);
        let tag = match outcome {
            Outcome::Applied(_) => 0,
            Outcome::WouldApply(_) => 1,
            Outcome::Skipped(_) => 2,
            Outcome::Failed(_) => 3,
        };
        let (reason, value, count) = match &outcome {
            Outcome::Applied(w) | Outcome::WouldApply(w) => (0, &w.revision, w.bytes),
            Outcome::Failed(r) | Outcome::Skipped(r) => {
                let id = if r.id == ids::FIX_IO_FAILED {
                    1
                } else if r.id == ids::FIX_STALE_REVISION {
                    2
                } else if r.id == ids::FIX_EDIT_INVALID {
                    3
                } else {
                    panic!("unexpected reason {:?}", r.id)
                };
                (id, &r.detail, 0)
            }
        };
        let after = if kind == 0 || kind == 8 {
            fs::read(&path).unwrap()
        } else {
            vec![]
        };
        if kind == 0 && tag != 0 {
            assert_eq!(bytes, after)
        }
        if kind == 8 {
            assert_eq!(bytes, fs::read(root.join("link")).unwrap())
        }
        let observed = serde_json::json!([
            edit::encode(&refs),
            bytes,
            dry,
            ty,
            links,
            err,
            tag,
            reason,
            value,
            count,
            after
        ]);
        results.push(observed);
        drop(socket);
        fs::remove_dir_all(root).unwrap();
    };
    let s = b"colour = blue\n";
    let one = edit("f", s, &[(9, 13, "green")]);
    for kind in [1, 2, 3, 4, 8, 9] {
        check(kind, s, &[one.clone()], false)
    }
    for dry in [false, true] {
        check(0, s, &[one.clone()], dry);
        check(
            0,
            s,
            &[one.clone(), one.clone(), edit("./f", s, &[(0, 6, "color")])],
            dry,
        );
        check(
            0,
            s,
            &[one.clone(), edit("f", s, &[(1, 12, "this"), (33, 31, "")])],
            dry,
        );
        check(0, s, &[edit("f", s, &[(3, 3, "x"), (3, 3, "y")])], dry);
        check(
            0,
            s,
            &[edit(
                "f",
                s,
                &[
                    (2, 4, "x"),
                    (1, 10, "a"),
                    (2, 8, "b"),
                    (9, 7, "invalid"),
                    (9, 30, ""),
                ],
            )],
            dry,
        );
        check(0, s, &[edit("f", s, &[(0, usize::MAX, "")])], dry);
        check(
            0,
            s,
            &[edit("f", s, &[(30, 40, "")]), edit("f", b"old", &[])],
            dry,
        );
        check(0, b"old", &[one.clone()], dry);
        let u = "éx🪴".as_bytes();
        check(0, u, &[edit("f", u, &[(1, 3, ""), (2, 6, "")])], dry);
        check(0, u, &[edit("f", u, &[(0, 2, "a"), (3, 7, "b")])], dry);
        check(
            0,
            b"\xff\x00",
            &[edit("f", b"\xff\x00", &[(1, 2, "x")])],
            dry,
        );
        check(0, b"", &[], dry);
        check(0, s, &[edit("f", s, &[(0, s.len(), "")])], dry);
        for size in [55, 56, 63, 64, 65, 127, 128, 129] {
            let b = vec![b'a'; size];
            check(0, &b, &[edit("f", &b, &[(size, size, "!")])], dry);
        }
    }
    println!("{}", serde_json::to_string(&results).unwrap());
}
