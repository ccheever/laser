#[test]
fn observed_normalization() {
    let mut f = file(vec![Node::Empty(sp(5))]);
    normalize_merged(&mut f).unwrap();
    assert!(
        f.components[0].view.is_empty(),
        "normalization not observed"
    );
    let answers = std::fs::read(std::env::var("NORM_ANSWERS").unwrap()).unwrap();
    let mut b = answers.as_slice();
    let mut total = 0;
    while !b.is_empty() {
        let id = u32::from_le_bytes(b[0..4].try_into().unwrap());
        b = &b[12..];
        let before = Input::unpack(&mut b);
        let expected = Input::unpack(&mut b);
        let mut f = File::read(&before.document(), u64::from(before.nr - 1));
        let err = normalize_merged(&mut f).err();
        let mut result = Input::default();
        f.write(&mut result);
        err.write(&mut result);
        assert!(result.packed() == expected.packed(), "fixture {id}");
        total += 1;
    }
    println!("compared {total} adapted trees");
}

#[test]
fn k_answer() {
    let mut f = file(vec![]);
    f.names.vnext_mut().app = Some(AppDecl {
        root: "absent".into(),
        capabilities: vec![],
        span: sp(1),
    });
    let err = normalize_merged(&mut f).unwrap_err();
    assert_eq!(err.id, "syntax-app-unknown-root");
    let expected = if std::env::var_os("NORM_CHALLENGE").is_some() {
        "`app absent` returned by challenge K library"
    } else {
        "`app absent` names no component declared in this file"
    };
    assert_eq!(err.message, expected, "K answer not observed");
}
