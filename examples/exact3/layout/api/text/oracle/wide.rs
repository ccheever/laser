use exact_layout::*;
use std::hash::{Hash, Hasher};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn case<T: std::fmt::Debug>(name: &str, f: impl FnOnce() -> T) {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(v) => println!("{name} {v:?}"),
        Err(_) => println!("{name} panic"),
    }
}

fn main() {
    let big = 1usize << 32;
    let input = ShapeInput {
        paragraph: ShapeParagraph::from("hello"),
        target: 0..5,
        context: 0..5,
        font: FontId(0),
        features: FeatureSetId(0),
        level: BidiLevel(0),
        script: Script(0),
        lang: Lang(0),
        metric_revision: 0,
    };
    let glyph = Glyph {
        id: 1,
        cluster: 0,
        advance: 1.,
        x_offset: 0.,
        y_offset: 0.,
    };
    case("capacity", || ShapeParagraph::with_capacity(big));
    for n in [big, big - 1, big + 1, usize::MAX] {
        println!("endpoint {n}");
        let mut r = input.request();
        r.context = 0..n;
        case("context", || r.accepts_glyph(&glyph, None));
        r.context = 0..5;
        r.target = 0..n;
        case("target", || r.accepts_glyph(&glyph, None));
        r.context = 0..n;
        r.level = BidiLevel(1);
        case("both_rtl", || r.accepts_glyph(&glyph, Some(0)));
        let mut other = input.clone();
        other.target = 0..n;
        case("order", || other.cmp(&input));
        other.context = 0..n;
        case("request", || other.request().context);
        let mut row = LineRecord::default();
        row.bytes = 0..n;
        case("bytes", || LinesHash::of(&[row]).finish());
        let g = LineGlyph {
            glyph,
            face: 0,
            source: n..n.saturating_add(1),
            position: Default::default(),
        };
        case("equal", || g == g.clone());
        case("glyph_hash", || {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            g.hash(&mut h);
            h.finish()
        });
        case("lookup", || {
            let arena = FragmentArena::default();
            let mut rows = vec![LineRecord {
                glyphs: vec![g],
                ..Default::default()
            }];
            let mut ids = vec![];
            for _ in 0..2 {
                let mut job = LineIntern::of(rows.clone());
                ids.push(arena.poll_lines(&mut job, &mut Budget::new(1)));
                rows[0].glyphs[0].source.start &= 0xffff_ffff;
            }
            ids
        });
        let mut row = LineRecord::default();
        row.text_ranges.push(LineTextRange {
            character: ' ',
            source: 0..n,
            position: Default::default(),
            width: Default::default(),
        });
        case("text", || LinesHash::of(&[row]).finish());
        let mut row = LineRecord::default();
        row.atomics.push(LineAtomic {
            node: NodeKey {
                index: 0,
                generation: 0,
            },
            source: 0..n,
            bounds: Default::default(),
        });
        case("atomic", || LinesHash::of(&[row]).finish());
        let mut row = LineRecord::default();
        row.selection_extension = Some(LineSelectionExtension {
            source: 0..n,
            advance: Default::default(),
        });
        case("extension", || LinesHash::of(&[row]).finish());
    }
}
