// op_select op_run op_word op_exit op_path
use exact_op::*;
#[test]
fn check_bindings() {
    let r = Request {
        verb: "go",
        host: None,
        target: None,
        flags: [("x", true)].into(),
        args: [
            ("n", Some(Arg::Integer(-7))),
            ("p", Some(Arg::Path("file".into()))),
        ]
        .into(),
        cwd: "here".into(),
        argv: vec![],
    };
    assert!(r.flag("x"));
    assert_eq!(r.integer("n"), Some(-7));
    assert_eq!(r.input()["args"]["n"], -7);
    assert_eq!(r.input()["args"]["p"], "file");
    assert_eq!(Verdict::of(&[], false).word(), "pass");
    assert_eq!(Verdict::Internal.exit_code(), 4);
}
