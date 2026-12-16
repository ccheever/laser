// Each expression sees a fresh counter. Prepare all arguments outside it.
macro_rules! cases {
    ($lib:ident, $visit:ident) => {{
        use $lib::*;
        let s = "alpha";
        let faces = Atoms::parse("[]", r#"[{"source":"x","label":"label"}]"#);
        let r = Range { start: 0, end: 1 };
        let a = Atoms::default();
        let v = style(s, None);
        let p = pieces(s);
        let e = edit(s, r, Command::Bold);
        let mut out = String::from("!");
        $visit!(40, Range::new(0, 1));
        $visit!(41, Range::caret(1));
        $visit!(12, Atoms::parse("[]", "[]"));
        $visit!(12, a.spoken());
        $visit!(42, a.is_empty());
        $visit!(38, faces.face("x"));
        $visit!(1, style(s, None));
        $visit!(2, style_with(s, Some(r), &a));
        $visit!(3, plain(s));
        $visit!(3, plain_with(s, &a));
        $visit!(3, plain_range(s, r, &a));
        $visit!(4, embed(s));
        $visit!(39, Provider::YouTube.name());
        $visit!(0, video("x.mp4"));
        $visit!(5, segments(s, 20));
        $visit!(6, segments_with_fences(s, 20));
        $visit!(7, pieces(s));
        $visit!(7, pieces_with(s, &a));
        $visit!(20, spoken(&p));
        $visit!(10, reply_runs(s));
        $visit!(15, selection(s, r));
        $visit!(21, edit(s, r, Command::Bold));
        $visit!(19, e.apply(s));
        $visit!(17, wire::command("bold", ""));
        $visit!(11, {
            wire::json_string(&mut out, "x\"\u{1}");
            out.clone()
        });
        $visit!(13, wire::style(s, None));
        $visit!(8, wire::selection(s, r));
        $visit!(8, wire::selection_with(s, r, &a));
        $visit!(9, wire::edit(s, r, "bold", ""));
        $visit!(18, wire::styled(&v));
    }};
}

fn main() {
    let mut answers = Vec::new();
    macro_rules! reference {
        ($tag:expr, $expr:expr) => {{
            answers.push(format!("{:?}", $expr));
        }};
    }
    cases!(stock, reference);
    let arg = std::env::args().nth(1).unwrap();
    if arg == "stock" {
        for result in answers {
            println!("{result}");
        }
        return;
    }
    let change = arg == "change";
    let mut index = 0;
    macro_rules! compare {
        ($tag:expr, $expr:expr) => {{
            let expected = &answers[index];
            index += 1;
            port::begin(index, if change { $tag } else { u32::MAX });
            let actual = format!("{:?}", $expr);
            let calls = port::finish();
            assert!(
                calls.contains(&$tag),
                "missed {index} {} in {:?}",
                stringify!($expr),
                calls
            );
            if change {
                assert_ne!(&actual, expected, "ignored {index} {}", stringify!($expr));
            } else {
                assert_eq!(&actual, expected, "wrong {index} {}", stringify!($expr));
            }
        }};
    }
    cases!(port, compare);
    assert_eq!(index, answers.len());
    for s in [
        "",
        "a **b**",
        "plain text",
        "🐚",
        &"a".repeat(2048),
        &"a".repeat(2049),
    ] {
        port::begin(0, if change { 3 } else { u32::MAX });
        let actual = port::plain(s);
        assert!(port::finish().contains(&3), "missed plain {}", s.len());
        assert_eq!(actual == stock::plain(s), !change);
        port::begin(0, if change { 10 } else { u32::MAX });
        let actual = port::reply_runs(s);
        assert!(
            port::finish().contains(&10),
            "missed reply_runs {}",
            s.len()
        );
        assert_eq!(
            format!("{actual:?}") == format!("{:?}", stock::reply_runs(s)),
            !change
        );
    }
}
