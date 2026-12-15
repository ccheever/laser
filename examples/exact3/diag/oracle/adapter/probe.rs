// Compiled once against unmodified Rust during harvesting and once against
// the integration adapter. Each observed result must come from its K call.
pub fn exercise(mut observe: impl FnMut(u64, &str)) -> String {
    use api::{catalog, ids, Applicability, Diagnostic, FileEdit, Fix, Range};
    use std::fmt::Write;
    let mut answers = String::new();
    macro_rules! probe {
        ($bits:expr, $call:expr) => {{
            let answer = $call;
            observe($bits, stringify!($call));
            writeln!(&mut answers, "{:?}", answer).unwrap();
            answer
        }};
    }
    let id = ids::FIX_EDIT_INVALID;
    let level = Applicability::PossiblyWrong;
    probe!(1 << 18, id.doc());
    probe!(1 << 19, level.describe());
    let r = probe!(1 << 40, Range::in_text("f", "é\nx", 1, 3));
    let d = probe!(1 << 23, Diagnostic::new(id, "line1\r\nline2"));
    let d = probe!(1 << 30, d.range(r.clone()));
    let d = probe!(1 << 31, d.lost("x"));
    let d = probe!(1 << 32, d.expected("a"));
    let d = probe!(1 << 33, d.actual("b"));
    let d = probe!(1 << 34, d.host_fact("host", "fact"));
    let d = probe!(1 << 35, d.related(r, "note"));
    let command = probe!(1 << 38, Fix::command("title", level, ["a", "b"]));
    let d = probe!(1 << 36, d.fix(command));
    let hash = probe!(1 << 1, api::revision(b"abc"));
    let edit = FileEdit {
        file: "f".into(),
        revision: hash,
        replacements: vec![],
    };
    probe!(1 << 39, Fix::edit("edit", level, vec![edit.clone()]));
    let _ = probe!(1 << 13, api::plan_file("f", b"abc", &[&edit]));
    let _ = probe!(
        (1 << 12) | (1 << 4),
        api::plan_edits(&[&edit], |_| Ok::<_, String>(b"abc".to_vec()))
    );
    probe!(1 << 2, api::render_argv(&["a b".into()]));
    let entry = probe!(1 << 20, catalog::find(id.name)).unwrap();
    probe!(1 << 5, entry.diagnostic());
    probe!(1 << 17, catalog::show_files(entry.input));
    probe!(1 << 9, entry.explain());
    probe!(1 << 8, catalog::reference());
    let mut chain = d;
    for depth in 1..=71 {
        let parent = Diagnostic::new(id, "outer");
        observe(1 << 23, "new");
        chain = parent.consequence(chain);
        observe(1 << 37, "consequence");
        if [62, 63, 64, 70].contains(&depth) {
            let leaf = Diagnostic::new(id, "leaf");
            observe(1 << 23, "new");
            probe!(1 << 37, chain.clone().consequence(leaf));
            probe!(1 << 3, api::render(&chain));
        }
    }
    answers
}
