// Physical sizes and boundaries from the second independent review.
use exact_layout::*;

fn main() {
    windows();
    let count = 430_000_000;
    let p = ShapeParagraph::from("a".repeat(count));
    let out = format!("{p:?}");
    assert_eq!(out.len(), count + 2);
    assert_eq!(out.as_bytes()[0], b'"');
    assert_eq!(out.as_bytes()[count + 1], b'"');
    assert_eq!(&out[1..=count], p.as_str());
    println!("debug {}", out.len());
}

fn windows() {
    let mut cases = 0;
    for left in 16379..=16385 {
        let text = format!(
            "{}𐀀\\\0\n\u{301}\"{}",
            "a".repeat(left),
            "b".repeat(32768 - left)
        );
        let input = ShapeInput {
            paragraph: ShapeParagraph::from(text.as_str()),
            target: 1..text.len() - 1,
            context: 0..text.len(),
            font: FontId(1),
            features: FeatureSetId(0),
            level: BidiLevel(0),
            script: Script(0),
            lang: Lang(0),
            metric_revision: 0,
        };
        assert_eq!(format!("{:?}", input.paragraph), format!("{text:?}"));
        for level in [0, 1] {
            let mut r = input.request();
            r.level = BidiLevel(level);
            let mut run = DeterministicShaper::default().shape(&r);
            let mut want = text[r.target.clone()]
                .char_indices()
                .map(|(i, c)| (i as u32 + 1, c as u32))
                .collect::<Vec<_>>();
            if level == 1 {
                want.reverse()
            }
            assert_eq!(
                run.glyphs
                    .iter()
                    .map(|g| (g.cluster, g.id))
                    .collect::<Vec<_>>(),
                want
            );
            assert!(r.accepts(&run));
            for bits in [&run.unsafe_to_break, &run.unsafe_to_concat] {
                assert_eq!(bits.as_ref().unwrap(), &vec![false; want.len()]);
            }
            run.glyphs.swap(16383, 16384);
            assert!(!r.accepts(&run));
            cases += 1;
        }
    }
    println!("windows {cases}");
}
