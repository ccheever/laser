#![allow(dead_code, unused_imports)]
use exact_diag::{ids, revision, Action, Applicability, Diagnostic, FileEdit, Fix, Replacement};
use exact_op::every;
use model::{Asked, File, Item, Outcome, Reason};
use serde_json::json;
use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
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
#[cfg(typed)]
include!("schedule.rs");
#[cfg(not(typed))]
include!("schedule_stock.rs");

fn edit(name: &str, pos: usize, text: &str) -> FileEdit {
    FileEdit {
        file: name.to_owned(),
        revision: revision(b"abc"),
        replacements: vec![Replacement {
            start: pos,
            end: pos + 1,
            text: text.to_owned(),
        }],
    }
}
fn record(id: &str) -> Diagnostic {
    Diagnostic::new(ids::FIX_EDIT_INVALID, id)
}
fn examples() -> Vec<Vec<Diagnostic>> {
    use Applicability::*;
    let command = Fix::command("only", None, ["exact", "help", "fix"]);
    let first = Fix::edit(
        "one",
        MachineApplicable,
        vec![edit("a", 0, "F"), edit("b", 1, "G")],
    );
    let alias = Fix::edit(
        "two",
        MachineApplicable,
        vec![edit("./via", 2, "H"), edit("b", 1, "G")],
    );
    let rejected = Fix::edit(
        "reader",
        PossiblyWrong,
        vec![edit("a", 0, "a"), edit("b", 0, "b")],
    );
    let step = Fix::edit("step", None, vec![edit("./a", 0, "X")]);
    let conflict = Fix::edit("three", MachineApplicable, vec![edit("./a", 0, "Y")]);
    let missing = Fix::edit(
        "missing",
        MachineApplicable,
        vec![
            edit("lost/./sub", 1, ""),
            edit("lost//sub", 2, "a"),
            edit("lost/../sub", 0, "x"),
        ],
    );
    let empty = Fix::edit("zero", MachineApplicable, vec![]);
    let forest = vec![
        record("first")
            .fix(command.clone())
            .fix(rejected.clone())
            .fix(first.clone())
            .consequence(
                record("child")
                    .fix(step.clone())
                    .consequence(record("grandchild").fix(alias.clone())),
            )
            .consequence(record("another child").fix(missing.clone())),
        record("second")
            .fix(empty.clone())
            .fix(command.clone())
            .fix(first.clone()),
    ];
    vec![
        vec![],
        vec![record("unrepaired")],
        vec![record("command").fix(command.clone()).fix(empty)],
        vec![record("edit").fix(first.clone())],
        vec![record("reader").fix(rejected.clone()).fix(step.clone())],
        vec![record("mix").fix(step).fix(first.clone()).fix(rejected)],
        vec![record("two files").fix(first.clone()).fix(alias.clone())],
        vec![record("partial").fix(first).fix(conflict).fix(alias)],
        vec![record("absent").fix(missing)],
        forest,
    ]
}
fn run(roots: &[Diagnostic], dry: bool) -> serde_json::Value {
    let cwd = Path::new("order-fixture");
    fs::create_dir(cwd).unwrap();
    for name in ["a", "b"] {
        fs::write(cwd.join(name), b"abc").unwrap()
    }
    symlink("a", cwd.join("via")).unwrap();
    let dir = cwd.canonicalize().unwrap();
    #[cfg(not(typed))]
    let (records, asked) = {
        let rows = roots.iter().flat_map(every).collect::<Vec<_>>();
        let edits = enumerate(&rows, cwd);
        (rows, edits)
    };
    #[cfg(typed)]
    let (records, asked, loan) = schedule(roots, cwd);
    let links = records
        .iter()
        .map(|d| {
            let mut owner = roots;
            let mut parent = 0;
            for (i, p) in records.iter().enumerate() {
                if p.consequences.iter().any(|c| std::ptr::eq(c, *d)) {
                    owner = &p.consequences;
                    parent = i + 1;
                }
            }
            (
                parent,
                owner.iter().position(|c| std::ptr::eq(c, *d)).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    #[cfg(typed)]
    let observations: Vec<_> = (0..asked.len()).map(|i| {
        let (record,fix,edit) = asked.edit(&records,i);
        let (written,identity) = asked.file(i);
        Asked { record,fix,edit,file: File {written:written.into(),identity:identity.into()} }
    }).collect();
    #[cfg(not(typed))]
    let observations=&asked;
    let names = observations
        .iter()
        .map(|a| {
            let fix = records[a.record]
                .fixes
                .iter()
                .position(|f| std::ptr::eq(f, a.fix))
                .unwrap();
            let Action::Edit { files } = &a.fix.action else {
                unreachable!()
            };
            let edit = files.iter().position(|e| std::ptr::eq(e, a.edit)).unwrap();
            let from = &a.file.identity;
            let normalized = from
                .strip_prefix(&dir)
                .map(|s| Path::new("/fixture").join(s))
                .unwrap_or_else(|_| from.clone());
            json!([
                a.record,
                fix,
                edit,
                a.fix.applicability as u32,
                a.file.written,
                normalized
            ])
        })
        .collect::<Vec<_>>();
    #[cfg(not(typed))]
    let items = decide(asked, dry);
    #[cfg(typed)]
    let items = decide(&records, asked, &loan, dry);
    let outcomes = items
        .iter()
        .map(|a| match &a.outcome {
            Outcome::Applied(w) | Outcome::WouldApply(w) => json!([
                a.record,
                a.file.written,
                a.outcome.word(),
                w.revision,
                w.bytes
            ]),
            Outcome::Skipped(r) | Outcome::Failed(r) => json!([
                a.record,
                a.file.written,
                a.outcome.word(),
                r.id.name,
                r.detail
            ]),
        })
        .collect::<Vec<_>>();
    let result = json!([
        roots,
        dry,
        links,
        names,
        outcomes,
        fs::read(cwd.join("a")).unwrap(),
        fs::read(cwd.join("b")).unwrap()
    ]);
    fs::remove_dir_all(cwd).unwrap();
    result
}
// Include the projection and resolution of the entire forest. A separate
// run also completes both real files and the two missing identities.
fn measure(task: &str) {
    let cwd = Path::new("order-fixture");
    let roots = examples().pop().unwrap();
    fs::create_dir(cwd).unwrap();
    symlink("a", cwd.join("via")).unwrap();
    let apply = task == "apply";
    let only = task == "schedule";
    let count = if only { 48 } else { 4 };
    let mut elapsed = 0;
    for _ in 0..count {
        for name in ["a", "b"] {
            fs::write(cwd.join(name), b"abc").unwrap()
        }
        let start = std::time::Instant::now();
        #[cfg(not(typed))]
        let (records, asked) = {
            let rows = roots.iter().flat_map(every).collect::<Vec<_>>();
            let edits = enumerate(&rows, cwd);
            (rows, edits)
        };
        #[cfg(typed)]
        let (records, asked, loan) = schedule(&roots, cwd);
        assert_eq!(std::hint::black_box(&records).len(), 5);
        assert_eq!(std::hint::black_box(&asked).len(), 12);
        if !only {
            #[cfg(not(typed))]
            let items = decide(asked, !apply);
            #[cfg(typed)]
            let items = decide(&records, asked, &loan, !apply);
            assert_eq!(std::hint::black_box(&items).len(), 12);
            drop(items);
        } else {
            drop(asked);
        }
        #[cfg(typed)]
        drop(loan);
        drop(records);
        elapsed += start.elapsed().as_nanos();
        assert_eq!(
            fs::read(cwd.join("a")).unwrap(),
            if apply { b"FbH" } else { b"abc" }
        );
        assert_eq!(
            fs::read(cwd.join("b")).unwrap(),
            if apply { b"aGc" } else { b"abc" }
        );
        assert_eq!(fs::read_dir(cwd).unwrap().count(), 3);
    }
    fs::remove_dir_all(cwd).unwrap();
    println!("{elapsed} {count}");
}

fn main() {
    if let Some(task) = std::env::args().nth(1) {
        assert!(matches!(task.as_str(), "schedule" | "apply" | "dry"));
        return measure(&task);
    }
    let mut rows = vec![];
    for r in examples() {
        for dry in [false, true] {
            rows.push(run(&r, dry))
        }
    }
    let mut paths = vec![];
    for cwd in ["nonexistent", ".", "/tmp-nonexistent", "", "missing//sub/"] {
        for name in [
            "none",
            "/missing",
            "./q",
            "q/./",
            "../absent",
            "q////./r",
            "é/q",
            "／",
        ] {
            paths.push(json!([
                cwd,
                name,
                Path::new(cwd).join(name),
                identity(Path::new(cwd), name)
            ]))
        }
    }
    println!("{}", json!([rows, paths]));
}
