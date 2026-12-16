// First compare each observation to the stock implementation. In the
// second call the binding changes a successful response after K returns.
use super::*;
use exact_text::lines::Line;
use stock::Typesetter as _;

fn probe<T: std::fmt::Debug + Eq>(
    entry: &str,
    hook: &'static str,
    expected: T,
    altered: T,
    mut call: impl FnMut() -> T,
) {
    assert_eq!(call(), expected);
    laser_typeset::inject(hook);
    let actual = call();
    laser_typeset::inject("");
    let returned = if env!("STOCK_ENTRY") == entry {
        expected
    } else {
        actual
    };
    assert_eq!(returned, altered, "ignored K answer for {entry}");
    println!("effect {entry} {hook}");
}

pub fn check() {
    let items = Items::plain("abc");
    let t = [TextStyle::default()];
    let s = Settings {
        width: LayoutUnit::from_raw(64000),
        ..Default::default()
    };
    let f = whitespace::phase_one(&items, &t);
    let mut a = stock::EngineTypesetter::new(DeterministicShaper::default());
    let mut b = port::EngineTypesetter::new(DeterministicShaper::default());
    let lines = stock::lines(&mut a, &items, &t, &s, None).unwrap();
    let mut reader = a.paragraph(&items, &t, &s).unwrap();
    let mut open = || b.paragraph(&items, &t, &s);
    probe(
        "paragraph",
        "typeset_prepared",
        Ok(()),
        Err("text-indent"),
        || open().map(|_| ()).map_err(|e| e.0),
    );
    let count = |v: Vec<Line>| v.len();
    probe(
        "rest",
        "typeset_receive",
        stock::rest(&mut *reader, None).map(count).map_err(|e| e.0),
        Err("text-indent"),
        || {
            port::rest(&mut *open().unwrap(), None)
                .map(count)
                .map_err(|e| e.0)
        },
    );
    reader.rewind(&s);
    probe(
        "next_line",
        "typeset_reply",
        reader.next_line(None).unwrap().is_some(),
        false,
        || open().unwrap().next_line(None).unwrap().is_some(),
    );
    reader.rewind(&s);
    probe(
        "rewind",
        "typeset_offer",
        reader.next_line(None).map(|v| v.is_some()).map_err(|e| e.0),
        Err("text-indent"),
        || {
            let mut p = open().unwrap();
            p.rewind(&s);
            p.next_line(None).map(|v| v.is_some()).map_err(|e| e.0)
        },
    );
    probe(
        "lines",
        "typeset_opened",
        Ok(lines.len()),
        Err("text-indent"),
        || {
            port::lines(&mut b, &items, &t, &s, None)
                .map(count)
                .map_err(|e| e.0)
        },
    );
    probe(
        "law",
        "typeset_law",
        stock::law(&lines, &f, &t, s.direction),
        Err("changed law".to_owned()),
        || port::law(&lines, &f, &t, s.direction),
    );
}
