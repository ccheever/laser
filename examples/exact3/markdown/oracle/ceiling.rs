// The fourth review's full inputs and calls. Run one at a time.
fn text(n: usize) -> String {
    "a. ".repeat(n / 3)
}

#[test]
fn line() {
    for n in [90_000_000, 84_300_000, 84_000_000] {
        let s = text(n);
        assert!(stock::plain(&s) == port::plain(&s), "line {n}");
    }
}
#[test]
fn bracket() {
    let s = "[a\n".repeat(27_000_000);
    assert!(stock::plain(&s) == port::plain(&s));
}
#[test]
fn flat_style() {
    let s = "a.".repeat(43_000_000);
    assert_eq!(
        format!("{:?}", stock::style(&s, None)),
        format!("{:?}", port::style(&s, None))
    );
}
#[test]
fn line_sel() {
    let s = text(90_000_000);
    assert_eq!(
        format!("{:?}", stock::selection(&s, stock::Range::caret(1))),
        format!("{:?}", port::selection(&s, port::Range::caret(1)))
    );
}
#[test]
fn flat_wire() {
    let s = "a.".repeat(43_000_000);
    assert!(stock::wire::style(&s, None) == port::wire::style(&s, None));
}
#[test]
fn flat_pieces() {
    let s = "a.".repeat(43_000_000);
    assert!(format!("{:?}", stock::pieces(&s)) == format!("{:?}", port::pieces(&s)));
}
#[test]
fn flat_edit() {
    let s = "a.".repeat(43_000_000);
    assert!(
        stock::wire::edit(&s, stock::Range::new(0, 1), "bold", "")
            == port::wire::edit(&s, port::Range::new(0, 1), "bold", "")
    );
}

// Compare a complete, unbreakable paragraph with inline markup at each end.
// The far marker and selection force the renderer to look past 32-bit word
// offsets even with a small returned value.
#[test]
fn matrix() {
    for n in [1_000_000, 16_000_000, 80_000_000, 256_000_000] {
        let mut s = String::from("**a** ");
        s.push_str(&"x.".repeat(n / 2 - 5));
        s.push_str(" *b*");
        assert_eq!(s.len(), n);
        let a = n as u32 - 3;
        let sr = stock::Range::new(a, a + 1);
        let kr = port::Range::new(a, a + 1);
        assert!(stock::plain(&s) == port::plain(&s), "plain {n}");
        assert!(
            format!("{:?}", stock::style(&s, Some(sr)))
                == format!("{:?}", port::style(&s, Some(kr))),
            "style {n}"
        );
        assert!(
            format!("{:?}", stock::selection(&s, sr)) == format!("{:?}", port::selection(&s, kr)),
            "selection {n}"
        );
        assert!(
            stock::wire::edit(&s, sr, "bold", "") == port::wire::edit(&s, kr, "bold", ""),
            "wire edit {n}"
        );
        assert!(
            format!("{:?}", stock::pieces(&s)) == format!("{:?}", port::pieces(&s)),
            "pieces {n}"
        );
        assert!(
            stock::wire::style(&s, None) == port::wire::style(&s, None),
            "wire style {n}"
        );
        println!("matched six operations on {n} bytes");
    }
}

#[test]
fn huge_bold() {
    let s = "a".repeat(u32::MAX as usize + 1);
    assert_eq!(
        format!("{:?}", stock::wire::command("bold", &s)),
        format!("{:?}", port::wire::command("bold", &s))
    );
    assert_eq!(
        stock::wire::edit("a", stock::Range::caret(0), "bold", &s),
        port::wire::edit("a", port::Range::caret(0), "bold", &s)
    );
    assert_eq!(
        stock::wire::command(&s, "").is_none(),
        port::wire::command(&s, "").is_none()
    );
    for n in [s.len() - 1, s.len()] {
        assert_eq!(
            stock::reply_runs(&s[..n]).is_none(),
            port::reply_runs(&s[..n]).is_none()
        );
    }
}
#[test]
fn huge_link() {
    let s = "a".repeat(u32::MAX as usize + 1);
    match (
        stock::wire::command("link", &s),
        port::wire::command("link", &s),
    ) {
        (Some(stock::Command::Link(a)), Some(port::Command::Link(b))) => assert!(a == b),
        _ => panic!("link command lost its payload"),
    }
}
#[test]
fn huge_heading() {
    let mut s = "0".repeat(u32::MAX as usize);
    s.push('1');
    assert_eq!(
        format!("{:?}", stock::wire::command("heading", &s)),
        format!("{:?}", port::wire::command("heading", &s))
    );
    s.push('0');
    assert_eq!(
        stock::wire::command("heading", &s).is_none(),
        port::wire::command("heading", &s).is_none()
    );
}
#[test]
fn huge_json() {
    let s = "a".repeat(u32::MAX as usize + 1);
    let (mut a, mut b) = (String::from("same"), String::from("same"));
    stock::wire::json_string(&mut a, &s);
    port::wire::json_string(&mut b, &s);
    assert_eq!(a.len(), b.len());
    assert!(a == b);
}
#[test]
fn huge_video() {
    let mut s = "a".repeat(u32::MAX as usize - 1);
    s.push_str(".WeBM?q=x");
    assert_eq!(stock::video(&s), port::video(&s));
}

#[test]
fn wide_witnesses() {
    for banks in [8, 128] {
        let arg = "0".repeat(4096 * banks - 4096 - "heading".len() - 1) + "1";
        assert!(matches!(
            stock::wire::command("heading", &arg),
            Some(stock::Command::Heading(1))
        ));
        assert!(matches!(
            port::wire::command("heading", &arg),
            Some(port::Command::Heading(1))
        ));
    }
    let bad = r#"[{"name"="ok","prefix":"x"}]"#;
    assert!(stock::Atoms::parse(bad, "").is_empty());
    assert!(port::Atoms::parse(bad, "").is_empty());
    assert_eq!(stock::plain("a\nb"), "a\nb");
    assert_eq!(stock::plain("*a_ b*"), "a_ b");
}
