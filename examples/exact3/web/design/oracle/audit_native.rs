#[test]
fn audit_import_pages() {
    let mut data = Imports {
        limit: 12,
        ..Imports::default()
    };
    let a = Path::new("a");
    let name = Path::new("long/名/a/b/c/名");
    let s = "α🦀".repeat(30);
    assert!(data.put(None, a, "x") >= 0);
    assert!(data.put(None, name, &s) >= 0);
    assert_eq!(data.source(Path::new("entry"), "", a), Some("x"));
    assert_eq!(data.source(a, "", name), Some(s.as_str()));
    assert_eq!(data.put(Some(a), a, ""), -2);
    assert_eq!(data.put(Some(a), Path::new("missing"), &s), -4);
    assert!(data.put(Some(a), name, "new") >= 0);
    assert_eq!(
        data.iter().collect::<Vec<_>>(),
        vec![(a, "x"), (name, "new")]
    );
}

#[test]
fn audit_style_pages() {
    let mut a = Styles {
        limit: 9,
        ..Styles::default()
    };
    let mut b = Styles::default();
    let name = b"some/long/key";
    let css = "abc🦀".repeat(20);
    a.add(1, b"", "a");
    a.add(128, name, &css);
    b.add(1, b"", "a");
    b.add(128, name, &css);
    assert_eq!(a.assess(&b, true, false, false), (0, 0));
    assert_eq!(a.document(), b.document());
    let scheme = "dark".repeat(10);
    let paired = a.pair(&scheme).unwrap().unwrap();
    assert_eq!(
        paired.document(),
        b.pair(&scheme).unwrap().unwrap().document()
    );
    assert!(paired.pair("light").unwrap().is_none());
    assert_eq!(a.assess(&paired, true, false, false), (16, 1));
    a.add(128, b"second", "x");
    assert_eq!(a.assess(&b, true, false, false), (0, 2));
    assert!(matches!(a.pair("dark"), Err(-10)));
}
