use super::*;

#[test]
fn routes_fragment_flags_and_rejects_conflicting_destinations() {
    use crate::args::{Command, parse};
    let parse = |args: &[&str]| parse(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(
        parse(&["verify", "pkg", "--fragment"]).unwrap(),
        Command::VerifyFragment("pkg".into())
    );
    assert_eq!(
        parse(&[
            "fragment",
            "pkg",
            "--entry",
            "lex_spans",
            "--contract",
            "lexer-v1",
            "--check",
            "ir"
        ])
        .unwrap(),
        Command::Fragment(
            "pkg".into(),
            "lex_spans".into(),
            "lexer-v1".into(),
            "ir".into(),
            true
        )
    );
    for args in [
        vec![
            "fragment",
            "pkg",
            "--entry",
            "a",
            "--entry",
            "b",
            "--contract",
            "lexer-v1",
            "-o",
            "ir",
        ],
        vec![
            "fragment",
            "pkg",
            "--entry",
            "a",
            "--contract",
            "lexer-v1",
            "-o",
            "ir",
            "--check",
            "old",
        ],
        vec!["verify", "pkg", "--fragment", "--bogus"],
    ] {
        assert!(parse(&args).is_err());
    }
}

#[test]
fn refusal_never_creates_a_partial_directory() {
    let dir = runner::fresh_directory().unwrap();
    let source = dir.join("bad.lsr");
    fs::write(
        &source,
        "fn lex_spans() {\n if false {\n let x = 1.5\n }\n}\n",
    )
    .unwrap();
    let destination = dir.join("ir");
    let args = [
        "fragment",
        source.to_str().unwrap(),
        "--entry",
        "lex_spans",
        "--contract",
        "lexer-v1",
        "-o",
        destination.to_str().unwrap(),
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    let mut stdout = vec![];
    assert_eq!(
        crate::run_with_io(&args, &mut std::io::empty(), &mut stdout, &mut vec![]),
        2
    );
    assert!(
        String::from_utf8(stdout)
            .unwrap()
            .contains("E_FRAGMENT_TYPE")
    );
    assert!(!destination.exists());
    fs::remove_dir_all(dir).unwrap();
}
