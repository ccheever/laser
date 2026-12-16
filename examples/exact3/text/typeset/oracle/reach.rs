#[path = "../answers.rs"]
mod answers;
#[path = "../adapter/lib.rs"]
mod port;
use exact_layout::*;
use exact_text::{items::Items, lines::Settings, whitespace};
use exact_text_typeset as stock;
use laser_typeset::take_calls;
use port::Typesetter as _;

fn main() {
    let i = Items::plain("a");
    let mut t = [TextStyle::default()];
    t[0].properties_mut().indent.amount =
        LengthValue::AuthoredPercent(AuthoredPercentage::from_basis_points(200));
    let s = Settings {
        width: LayoutUnit::from_raw(64000),
        ..Default::default()
    };
    let mut engine = port::EngineTypesetter::new(DeterministicShaper::default());
    let mut original = stock::EngineTypesetter::new(DeterministicShaper::default());
    let expected = stock::lines(&mut original, &i, &t, &s, None).unwrap();
    let actual = if std::env::args().nth(1).is_some() {
        stock::lines(&mut original, &i, &t, &s, None).unwrap()
    } else {
        port::lines(&mut engine, &i, &t, &s, None).unwrap()
    };
    assert_eq!(expected, actual);
    let calls = take_calls();
    let mut count = calls.len();
    assert_eq!(
        calls,
        [
            "typeset_lines",
            "typeset_new",
            "typeset_paragraph",
            "typeset_prepared",
            "typeset_started",
            "typeset_opened",
            "typeset_next_line",
            "typeset_reply",
            "typeset_receive",
            "typeset_stored",
            "typeset_next_line",
            "typeset_reply",
            "typeset_receive",
            "typeset_close"
        ],
        "adapter skipped K"
    );
    let mut p = engine.paragraph(&i, &t, &s).unwrap();
    take_calls();
    p.rewind(&s);
    let calls = take_calls();
    count += calls.len();
    assert_eq!(
        calls,
        ["typeset_offer", "typeset_resolved", "typeset_started"]
    );
    port::law(&actual, &whitespace::phase_one(&i, &t), &t, s.direction).unwrap();
    let calls = take_calls();
    count += calls.len();
    assert_eq!(calls, ["typeset_law"]);
    println!("{count} binding calls matched for lines, rewind and law");
    answers::check();
}
