// Physical sizes and boundaries from the second independent review.
use exact_layout::*;

fn main() {
    windows();
    pages();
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

fn pages() {
    let n = 1 << 20;
    let text = format!("{}𐀀中{}", "é".repeat(n / 2 - 1), "z".repeat(4));
    let mut paragraph = ShapeParagraph::from(text.clone());
    let saved = paragraph.clone();
    paragraph.push('é');
    assert_eq!(saved, text.as_str());
    assert_ne!(paragraph, text.as_str());
    assert_eq!(paragraph, ShapeParagraph::from(format!("{text}é")));
    let mut exact = ShapeParagraph::from("a".repeat(n));
    exact.push('中');
    assert_eq!(exact, ShapeParagraph::from(format!("{}中", "a".repeat(n))));
    let mut input = ShapeInput {
        paragraph,
        target: 0..text.len(),
        context: 0..text.len() + 2,
        font: FontId(1),
        level: BidiLevel(0),
        features: FeatureSetId(0),
        script: Script(0),
        lang: Lang(0),
        metric_revision: 4,
    };
    let mut cases = 0;
    for level in [0, 1] {
        input.level = BidiLevel(level);
        let mut other = input.clone();
        other.paragraph = ShapeParagraph::from(input.paragraph.as_str());
        assert_eq!(input.cmp(&other), std::cmp::Ordering::Equal);
        let mut req = input.request();
        assert!(req.is_valid());
        let mut run = DeterministicShaper::default().shape(&req);
        let mut expected = text.char_indices().collect::<Vec<_>>();
        if level == 1 {
            expected.reverse();
        }
        assert_eq!(run.glyphs.len(), expected.len());
        for (glyph, (cluster, ch)) in run.glyphs.iter().zip(expected) {
            assert_eq!((glyph.cluster, glyph.id), (cluster as u32, ch as u32));
        }
        assert!(req.accepts(&run));
        run.glyphs.swap(0, 1);
        assert!(!req.accepts(&run));
        req.context.end = n;
        assert!(!req.is_valid());
        cases += 1;
    }
    println!("pages {cases}");
}
