// Substitute well-formed replies after the actual FFI call. No adapter
// entry can get these values by recomputing the original Rust answer.
#[test]
fn adapter_uses_results() {
    use crate::k::{check_replies, substitute};
    use crate::{catalog, ids, Applicability, Diagnostic, EditError, FileEdit, Fix, Range};
    let id = ids::FIX_EDIT_INVALID;
    let d = Diagnostic::new(id, "original");
    let range = Range::in_text("f", "x", 0, 1);
    let level = Applicability::PossiblyWrong;
    let fix = Fix::command("fix", level, ["a"]);
    let file = FileEdit {
        file: "f".into(),
        revision: crate::revision(b"x"),
        replacements: vec![],
    };
    let entry = catalog::find(id.name).unwrap();
    let mut other = d.clone();
    other.message = "substituted".into();
    let record = crate::encode(&other);
    macro_rules! changed {
        ($op:expr, $call:expr) => {{
            substitute($op, 0, &record);
            assert_eq!(
                $call.message,
                other.message,
                "discarded K reply for {}",
                stringify!($call)
            );
        }};
    }
    changed!(23, Diagnostic::new(id, "original"));
    changed!(30, d.clone().range(range.clone()));
    changed!(31, d.clone().lost("x"));
    changed!(32, d.clone().expected("x"));
    changed!(33, d.clone().actual("x"));
    changed!(34, d.clone().host_fact("host", "fact"));
    changed!(35, d.clone().related(range.clone(), "note"));
    changed!(36, d.clone().fix(fix.clone()));
    changed!(37, d.clone().consequence(other.clone()));
    changed!(5, entry.diagnostic().unwrap());
    let mut other_fix = fix.clone();
    other_fix.title = "substituted".into();
    substitute(38, 0, &crate::encode(&other_fix));
    assert_eq!(Fix::command("fix", level, ["a"]).title, other_fix.title);
    substitute(39, 0, &crate::encode(&other_fix));
    assert_eq!(
        Fix::edit("fix", level, vec![file.clone()]).title,
        other_fix.title
    );
    substitute(40, 0, b"");
    assert_eq!(Range::in_text("f", "x", 0, 1).line, range.line + 1);
    macro_rules! text_reply {
        ($op:expr, $call:expr) => {{
            substitute($op, 0, b"substituted");
            assert_eq!(
                $call,
                "substituted",
                "discarded K reply for {}",
                stringify!($call)
            );
        }};
    }
    text_reply!(1, crate::revision(b"x"));
    text_reply!(2, crate::render_argv(&["x".into()]));
    text_reply!(3, crate::render(&d));
    text_reply!(8, catalog::reference());
    text_reply!(9, entry.explain());
    text_reply!(17, catalog::show_files(entry.input));
    text_reply!(18, id.doc());
    let alternate = crate::run(19, &[1], &[]).unwrap();
    substitute(19, 0, &alternate);
    assert_eq!(Applicability::None.describe(), "machine-applicable");
    substitute(20, 0, b"1");
    assert_eq!(
        catalog::find(catalog::ENTRIES[0].id.name).unwrap().id.name,
        catalog::ENTRIES[1].id.name
    );
    let wire = b"U\x01\0\0\0f\x05\0\0\0probe";
    let expected = || {
        vec![EditError::Unreadable {
            file: "f".into(),
            error: "probe".into(),
        }]
    };
    substitute(13, 0, wire);
    assert_eq!(crate::plan_file("f", b"x", &[&file]), Err(expected()));
    substitute(12, 0, b"\x01\0\0\0z");
    substitute(4, 0, wire);
    let mut requests = vec![];
    let plans = crate::plan_edits(&[&file], |path| {
        requests.push(path.to_string());
        Ok::<_, String>(b"x".to_vec())
    });
    assert_eq!(requests, ["z"]);
    assert_eq!(plans, Err(expected()));
    check_replies();
    let mut called = 0u64;
    let _ = exercise(|bits, _| called |= bits);
    let replaced = crate::k::replaced();
    assert_eq!(called, replaced, "runtime operation lacks a substitution");
    std::fs::write(std::path::Path::new(env!("PROBE_ANSWERS")).with_extension("runtime"),
                   replaced.to_string()).unwrap();
}
