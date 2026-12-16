// Standalone reachability proof in the actual adapted lib test binary.
// It must pass before any individual call is disabled.
#[cfg(test)]
#[test]
fn policy_calls_without_gate() {
    use crate::{pieces, tree::Input};
    let table = Owners::parse("[[owner]]\npath='leaf'\nowner='one'\n").unwrap();
    assert_eq!(table.row("leaf/a").unwrap().owner, "one");
    assert!(table.coverage(["leaf/a"]).is_empty());
    let file = "loop/tables/units/u.toml";
    assert!(table.shared_file(file));
    let unit = "check='c'\npackage='p'".to_string();
    let long = "a".repeat(8192);
    let mut replies = std::cell::RefCell::new(Vec::new());
    let actual = table.authorize(
        file,
        [Ok(unit.clone()), Ok(unit)],
        Some(&table),
        || unreachable!(),
        |name, old| {
            assert_eq!(name, "p");
            replies.borrow_mut().push(old);
            Some(if old {
                long.clone()
            } else {
                "leaf".to_string()
            })
        },
    );
    assert_eq!(replies.get_mut(), &[true, false]);
    assert_eq!(actual,vec![Ok((format!("{file}: owners.toml: no owner row allows {long}; add its owner before submitting"),String::new())),
                            Ok((format!("{file}: owners.toml row leaf allows one"),"one".to_string()))]);
    let piece = "[[piece]]\npath='leaf'\nceiling=1\n";
    pieces::validate(piece).unwrap();
    pieces::transition(piece, piece).unwrap();
    assert_eq!(pieces::ceilings(piece).unwrap()["leaf"], 1);
    let bounds = "[seconds]\nceiling=1\n[shared_writers]\nceiling=2\n[measured_seconds]\nceiling=3";
    assert_eq!(pieces::replay_bounds("f", bounds).unwrap(), [1, 2, 3]);
    let file = "leaf/a.rs";
    let inputs = [(
        file.to_string(),
        Input::fixture(file, Ok(b"fn f() {}".to_vec())),
    )]
    .into();
    pieces::check_transition(&piece.replace('1', "2"), piece, "", &inputs).unwrap();
}
