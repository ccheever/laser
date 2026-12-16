#[test]
fn web_split_generated_scope_order() {
    for first in ["let $c;", "function f(){let $v;}", "$l()", "regionLibrary()"] {
        let inputs=BTreeMap::from([("a",format!("{HEAD}{first}}}")),("b","broken".to_owned())]);
        let expected=original_share(&inputs,&[]).unwrap();
        assert_eq!(expected,None);
        assert_eq!(share(&inputs,&[]),Ok(expected),"{first}");
    }
    for first in ["let $a;", "function f(){let $V;}", "$L()", "regionLibrarY()"] {
        let inputs=BTreeMap::from([("a",format!("{HEAD}{first}}}")),("b","broken".to_owned())]);
        let expected=original_share(&inputs,&[]);
        assert!(expected.is_err());
        assert_eq!(share(&inputs,&[]),expected);
    }
}
