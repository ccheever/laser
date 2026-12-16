use exact_layout::{DeterministicShaper, LayoutUnit, TextAlign, TextStyle, WhiteSpace};
use exact_text::{
    items::Items,
    lines::{Prepared, Settings},
};
use std::{hint::black_box, time::Instant};

fn main() {
    let mixed = std::env::args().nth(1).unwrap() == "mixed";
    let (word, white_space, text_align) = if mixed {
        (
            "  one\tاثنان three  ",
            WhiteSpace::BreakSpaces,
            TextAlign::Justify,
        )
    } else {
        (
            "Plain cached runs of Latin text. ",
            WhiteSpace::Normal,
            TextAlign::Left,
        )
    };
    let mut shape = DeterministicShaper { em: 7.375 };
    let style = TextStyle {
        white_space,
        text_align,
        ..Default::default()
    };
    let settings = Settings {
        width: LayoutUnit::from_raw(180 * 64),
        ..Default::default()
    };
    let p = Prepared::new(
        &Items::plain(&word.repeat(16)),
        &[style],
        settings,
        &mut shape,
    )
    .unwrap();
    let reference = p.layout(&mut shape, None);
    let start = Instant::now();
    for _ in 0..2048 {
        assert_eq!(black_box(&p).layout(&mut shape, None), reference);
    }
    println!(
        "{} {} {:?}",
        start.elapsed().as_nanos(),
        reference.len(),
        reference
    );
}
