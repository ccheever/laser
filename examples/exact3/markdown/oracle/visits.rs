// Each expression sees a fresh counter. Prepare all arguments outside it.
macro_rules! cases {
    ($lib:ident, $visit:ident) => {{
        use $lib::*;
        let s = "a **b**";
        let r = Range { start: 0, end: 1 };
        let a = Atoms::default();
        let v = style(s, None);
        let p = pieces(s);
        let e = edit(s, r, Command::Bold);
        let mut out = String::from("!");
        let mut expected = out.clone();
        stock::wire::json_string(&mut expected, "x\"\u{1}");
        $visit!(40, Range::new(0, 1));
        $visit!(41, Range::caret(1));
        $visit!(12, Atoms::parse("[]", "[]"));
        $visit!(12, a.spoken());
        $visit!(42, a.is_empty());
        $visit!(38, a.face("x"));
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
            assert_eq!(out, expected)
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
    let mut stock_results = answers.into_iter();
    macro_rules! compare {
        ($tag:expr, $expr:expr) => {{
            port::take_visits();
            let actual = $expr;
            let calls = port::take_visits();
            assert_eq!(
                format!("{actual:?}"),
                stock_results.next().unwrap(),
                "{}",
                stringify!($expr)
            );
            assert!(
                calls.contains(&$tag),
                "missed {} in {:?}",
                stringify!($expr),
                calls
            );
        }};
    }
    cases!(port, compare);
    assert!(stock_results.next().is_none());
}
