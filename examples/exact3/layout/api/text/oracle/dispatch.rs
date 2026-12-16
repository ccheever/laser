// Run twice, against the stock crate and against the installed overlay.
// Only the generated bindings can set a bit, after the K call succeeds.
// Snapshot before formatting the answer (Debug can itself call K).
use exact_layout::*;
use std::hash::{Hash, Hasher};

// Retain the callback boundaries as well as the final DefaultHasher digest.
#[derive(Default)]
struct Writes(Vec<String>);
impl Hasher for Writes {
    fn write(&mut self, data: &[u8]) {
        self.0.push(format!("bytes {data:?}"));
    }
    fn write_usize(&mut self, value: usize) {
        self.0.push(format!("usize {value}"));
    }
    fn write_i32(&mut self, value: i32) {
        self.0.push(format!("i32 {value}"));
    }
    fn finish(&self) -> u64 {
        0
    }
}

struct Cache(u32);
impl InlineCacheTable for Cache {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn close(self: Box<Self>, _: &FragmentArena) {}
}

fn hash<T: Hash>(x: &T) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    x.hash(&mut h);
    h.finish()
}

macro_rules! probe {
    ($case:expr,$name:literal,$abi:literal,$op:expr,$body:expr) => {{
        text_k::take($abi);
        let name = format!("{}@{}", $name, $case);
        let chosen = std::env::args().nth(1).as_deref() == Some(name.as_str());
        if chosen {
            text_k::arm($abi, $op);
        }
        let value = $body;
        let hit = text_k::take($abi) & (1u32 << $op) != 0;
        println!("{}\t{}\t{:?}", name, hit, value);
        if chosen {
            assert!(hit && text_k::fired());
            std::process::exit(0);
        }
        value
    }};
}

fn main() {
    if std::env::args().nth(1).is_some() {
        std::panic::set_hook(Box::new(|_| {}));
    }
    if std::panic::catch_unwind(probes).is_err() {
        assert!(text_k::fired());
        println!("{}\ttrue\t<panic>", std::env::args().nth(1).unwrap());
    }
}

fn probes() {
    for i in 0..4 {
        scenario(i);
    }
}

fn scenario(i: usize) {
    let source = ["aé", "b中", "x🦀", "z\0"][i];
    let em = [16., -0., f32::from_bits(1), -5.75][i];
    let level = [3, 0, 255, 254][i];
    let previous = [None, Some(1), Some(0), Some(2)][i];
    let font = probe!(
        i,
        "font",
        "call",
        1,
        FontId([18, 0, u32::MAX, 0x80000000][i])
    );
    probe!(i, "default_font", "defaults", 8, FontId::default());
    let generic = probe!(
        i,
        "generic",
        "call",
        1,
        FontId::generic([5, 0, 7, 255][i], i % 2 == 0)
    );
    let stack = probe!(
        i,
        "stack",
        "call",
        1,
        FontId::custom_stack([666, 0, 65535, 1][i], i % 2 != 0)
    );
    probe!(i, "generic_spec", "call", 1, generic.generic_spec());
    probe!(i, "stack_spec", "call", 1, stack.custom_stack_spec());
    probe!(i, "at_size", "defaults", 4, font.at_size(em));
    probe!(i, "size", "defaults", 7, font.size());
    probe!(i, "empty", "defaults", 9, ShapeParagraph::default());
    probe!(
        i,
        "reserve",
        "defaults",
        9,
        ShapeParagraph::with_capacity([3, 0, 1, 4096][i])
    );
    let mut p = probe!(i, "from_str", "owned_load", 0, ShapeParagraph::from(source));
    let q = probe!(
        i,
        "from_string",
        "owned_load",
        0,
        ShapeParagraph::from(source.to_owned())
    );
    let paged = format!("{}{}", "a".repeat(1 << 20), source);
    probe!(
        i,
        "resume",
        "owned_resume",
        0,
        ShapeParagraph::from(paged.as_str()).hash()
    );
    let fresh = probe!(
        i,
        "materialize",
        "owned_copy",
        0,
        ShapeParagraph::from(source)
    );
    probe!(i, "stored_hash", "owned_hash", 0, fresh.hash());
    probe!(i, "ptr_eq", "defaults", 10, p.ptr_eq(&q));
    probe!(i, "eq", "pair", 16, p == q);
    probe!(
        i,
        "eq_str",
        "pair",
        11,
        p == if i < 2 { source } else { "a" }
    );
    probe!(i, "as_str", "defaults", 11, p.as_str());
    probe!(i, "as_ref", "defaults", 12, AsRef::<str>::as_ref(&p));
    probe!(i, "deref", "defaults", 13, &*p);
    probe!(i, "debug", "call", 12, format!("{p:?}"));
    probe!(i, "push", "owned_append", 0, {
        p.push(['𐀀', 'a', 'é', '中'][i]);
        p.clone()
    });
    let mut detached = p.clone();
    probe!(i, "detach", "defaults", 16, {
        detached.push('x');
        (detached.clone(), p.clone())
    });
    probe!(i, "digest", "defaults", 14, p.hash());
    probe!(i, "paragraph_hash", "defaults", 5, hash(&p));
    let input = ShapeInput {
        paragraph: p,
        target: 1..source.len(),
        context: 0..source.len(),
        font,
        features: FeatureSetId(1),
        level: BidiLevel(level),
        script: Script(3),
        lang: Lang(4),
        metric_revision: 7,
    };
    let mut other = input.clone();
    other.metric_revision = [8, 0, u64::MAX, 6][i];
    probe!(i, "cmp", "order_request", 9, input.cmp(&other));
    probe!(
        i,
        "partial_cmp",
        "order_request",
        17,
        input.partial_cmp(&other)
    );
    other.metric_revision = input.metric_revision;
    other.context.end = usize::MAX;
    probe!(i, "context_cmp", "order_request", 9, input.cmp(&other));
    other.context.end = input.context.end;
    other.target.end = usize::MAX;
    probe!(i, "wide_cmp", "order_request", 9, input.cmp(&other));
    probe!(i, "wide_request", "wide_request", 1, other.request().target);
    let req = probe!(i, "request", "call", 13, input.request());
    probe!(i, "valid", "validate", 5, req.is_valid());
    let mut s = probe!(i, "shaper", "call", 3, DeterministicShaper::default());
    s.em = em;
    probe!(i, "context", "context", 0, s.shape(&req));
    probe!(i, "slice", "slice", 0, s.shape(&req));
    let mut extended = req.clone();
    extended.paragraph = &paged;
    extended.shared = None;
    extended.target = (1 << 20) + 1..paged.len();
    extended.context = 0..paged.len();
    probe!(i, "page", "page", 0, s.shape(&extended));
    let wide_run = probe!(i, "rebase", "rebase", 0, s.shape(&extended));
    probe!(i, "paged_check", "paged_check", 0, extended.is_valid());
    probe!(
        i,
        "paged_glyph",
        "paged_glyph",
        0,
        extended.accepts_glyph(&wide_run.glyphs[0], previous)
    );
    let run = probe!(i, "shape", "shape_window", 0, s.shape(&req));
    let mut nonfinite = DeterministicShaper {
        em: [
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
            f32::from_bits(0xffc00001),
        ][i],
    };
    probe!(i, "direct_shape", "shape_window", 0, nonfinite.shape(&req));
    probe!(i, "accept", "validate", 6, req.accepts(&run));
    probe!(
        i,
        "glyph",
        "wide_request",
        2,
        req.accepts_glyph(&run.glyphs[0], previous)
    );
    probe!(i, "metrics", "call", 3, s.metrics(font));
    probe!(i, "collector", "defaults", 0, s.collector().is_none());
    let _ = probe!(i, "poll_text", "defaults", 3, s.poll_text(&q));
    let _ = probe!(i, "poll_shape", "call", 14, s.poll_shape(&req));
    probe!(i, "limit", "defaults", 1, s.fallback_window_limit());
    probe!(i, "local", "call", 3, s.fallback_is_edit_local());
    let style = FontStyle::default();
    probe!(
        i,
        "fallback",
        "fallback",
        0,
        s.fallback(source, &style, Lang(i as _))
    );
    probe!(
        i,
        "window",
        "slice",
        0,
        s.fallback_window(source, 1..source.len(), &style, Lang(i as _))
    );
    probe!(
        i,
        "boundaries",
        "call",
        3,
        s.word_boundaries(source, Lang(i as _))
    );
    probe!(i, "capabilities", "call", 3, s.capabilities());

    let g = LineGlyph {
        glyph: run.glyphs[0],
        source: 1..source.len(),
        face: [2, 0, 71, 255][i],
        position: LayoutPoint {
            x: LayoutUnit::from_raw([-7, 0, 1, i32::MIN][i]),
            y: LayoutUnit::from_raw(29),
        },
    };
    probe!(i, "glyph_eq", "line_value", 2, g == g.clone());
    probe!(i, "glyph_hash", "line_value", 6, {
        let mut writes = Writes::default();
        g.hash(&mut writes);
        (hash(&g), writes.0)
    });
    let row = LineRecord {
        origin: g.position,
        bytes: i..source.len() + i,
        height: LayoutUnit::from_raw(i as i32),
        forced: i % 2 != 0,
        glyphs: vec![g],
        ..Default::default()
    };
    probe!(
        i,
        "row_eq",
        "equal",
        0,
        row == if i < 2 {
            row.clone()
        } else {
            LineRecord::default()
        }
    );
    let extension = LineSelectionExtension {
        source: i..[usize::MAX, 2, 3, 4][i],
        advance: row.height,
    };
    probe!(
        i,
        "extension_eq",
        "equal",
        0,
        extension
            == LineSelectionExtension {
                source: 1..u32::MAX as usize,
                ..extension.clone()
            }
    );
    let range = LineTextRange {
        character: source.chars().last().unwrap(),
        source: 0..1,
        position: row.origin,
        width: row.height,
    };
    probe!(i, "range_eq", "equal", 0, range == range.clone());
    let atomic = LineAtomic {
        node: NodeKey {
            index: i as _,
            generation: 2,
        },
        source: 1..2,
        bounds: row.bounds(),
    };
    probe!(i, "atomic_eq", "equal", 0, atomic == atomic.clone());
    probe!(i, "bounds", "line_value", 0, row.bounds());
    let mut h = LinesHash::default();
    probe!(i, "empty_hash", "hash", 0, LinesHash::default().finish());
    probe!(i, "is_empty", "hash", 4, h.is_empty());
    let mut left = [10, 3, usize::MAX, 42][i];
    probe!(i, "add_glyphs", "credit", 2, {
        h.add_glyphs(&row, &mut left);
        left
    });
    probe!(i, "add_part", "credit", 3, h.add_part(&row, &mut left));
    probe!(i, "lines", "hash", 5, h.lines());
    probe!(i, "finish", "hash", 4, h.finish());
    probe!(
        i,
        "of",
        "hash",
        1,
        LinesHash::of(std::slice::from_ref(&row)).finish()
    );
    probe!(
        i,
        "new",
        "hash",
        6,
        LineIntern::new(vec![row.clone()], &h).into_records()
    );
    probe!(
        i,
        "intern",
        "line_op",
        8,
        LineIntern::of(vec![row.clone()]).into_records()
    );
    let spare = LineIntern::of(vec![row.clone()]);
    probe!(i, "take", "line_value", 5, spare.into_records());
    let arena = FragmentArena::default();
    let mut job = LineIntern::of(vec![row.clone()]);
    probe!(
        i,
        "offer",
        "owned_offer",
        0,
        arena.poll_lines(&mut job, &mut Budget::new(0))
    );
    let id = probe!(
        i,
        "poll",
        "owned_poll",
        0,
        arena.poll_lines(&mut job, &mut Budget::new(1))
    )
    .unwrap();
    probe!(i, "records", "owned_records", 0, arena.lines(id));
    let mut job = LineIntern::of(vec![row]);
    probe!(
        i,
        "began",
        "line_value",
        3,
        arena.poll_lines(&mut job, &mut Budget::new(1))
    );
    probe!(i, "drop", "owned_finish", 5, drop(job));
    probe!(i, "release", "owned_finish", 3, {
        arena.release_lines(id);
        arena.lines(id).len()
    });
    let cache = InlineCacheSlot::default();
    probe!(
        i,
        "miss",
        "owned_cache",
        0,
        cache.with_if_present(|v: &mut Cache| v.0)
    );
    probe!(
        i,
        "init",
        "owned_cache",
        1,
        cache.with_or_init(|| Cache([7, 0, u32::MAX, 9][i]), |v| v.0)
    );
    probe!(
        i,
        "hit",
        "owned_cache",
        2,
        cache.with_if_present(|v: &mut Cache| v.0)
    );
}
