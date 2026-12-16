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
    ($name:literal,$abi:literal,$op:expr,$body:expr) => {{
        text_k::take($abi);
        let chosen = std::env::args().nth(1).as_deref() == Some($name);
        if chosen {
            text_k::arm($abi, $op);
        }
        let value = $body;
        let hit = text_k::take($abi) & (1u32 << $op) != 0;
        println!("{}\t{}\t{:?}", $name, hit, value);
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
    let font = probe!("font", "call", 1, FontId(18));
    probe!("default_font", "defaults", 8, FontId::default());
    let generic = probe!("generic", "call", 1, FontId::generic(5, true));
    let stack = probe!("stack", "call", 1, FontId::custom_stack(666, false));
    probe!("generic_spec", "call", 1, generic.generic_spec());
    probe!("stack_spec", "call", 1, stack.custom_stack_spec());
    probe!("at_size", "defaults", 4, font.at_size(8.));
    probe!("size", "defaults", 7, font.size());
    probe!("empty", "defaults", 9, ShapeParagraph::default());
    probe!("reserve", "defaults", 9, ShapeParagraph::with_capacity(3));
    let mut p = probe!("from_str", "owned_load", 0, ShapeParagraph::from("aé"));
    let q = probe!(
        "from_string",
        "owned_load",
        0,
        ShapeParagraph::from("aé".to_owned())
    );
    let fresh = probe!("materialize", "owned_copy", 0, ShapeParagraph::from("aé"));
    probe!("stored_hash", "owned_hash", 0, fresh.hash());
    probe!("ptr_eq", "defaults", 10, p.ptr_eq(&q));
    probe!("eq", "pair", 16, p == q);
    probe!("eq_str", "pair", 11, p == "aé");
    probe!("as_str", "defaults", 11, p.as_str());
    probe!("as_ref", "defaults", 12, AsRef::<str>::as_ref(&p));
    probe!("deref", "defaults", 13, &*p);
    probe!("debug", "call", 12, format!("{p:?}"));
    probe!("push", "owned_append", 0, {
        p.push('𐀀');
        p.clone()
    });
    let mut detached = p.clone();
    probe!("detach", "defaults", 16, {
        detached.push('x');
        (detached.clone(), p.clone())
    });
    probe!("digest", "defaults", 14, p.hash());
    probe!("paragraph_hash", "defaults", 5, hash(&p));
    let input = ShapeInput {
        paragraph: p,
        target: 1..3,
        context: 0..3,
        font,
        features: FeatureSetId(1),
        level: BidiLevel(3),
        script: Script(3),
        lang: Lang(4),
        metric_revision: 7,
    };
    let mut other = input.clone();
    other.metric_revision = 8;
    probe!("cmp", "order_request", 9, input.cmp(&other));
    probe!(
        "partial_cmp",
        "order_request",
        17,
        input.partial_cmp(&other)
    );
    other.metric_revision = input.metric_revision;
    other.context.end = usize::MAX;
    probe!("context_cmp", "order_request", 9, input.cmp(&other));
    other.context.end = input.context.end;
    other.target.end = usize::MAX;
    probe!("wide_cmp", "order_request", 9, input.cmp(&other));
    probe!("wide_request", "wide_request", 1, other.request().target);
    let req = probe!("request", "call", 13, input.request());
    probe!("valid", "validate", 5, req.is_valid());
    let mut s = probe!("shaper", "call", 3, DeterministicShaper::default());
    let run = probe!("shape", "shape_window", 0, s.shape(&req));
    let mut nonfinite = DeterministicShaper { em: f32::INFINITY };
    probe!("direct_shape", "shape_window", 0, nonfinite.shape(&req));
    probe!("accept", "validate", 6, req.accepts(&run));
    probe!(
        "glyph",
        "wide_request",
        2,
        req.accepts_glyph(&run.glyphs[0], None)
    );
    probe!("metrics", "call", 3, s.metrics(font));
    probe!("collector", "defaults", 0, s.collector().is_none());
    let _ = probe!("poll_text", "defaults", 3, s.poll_text(&q));
    let _ = probe!("poll_shape", "call", 14, s.poll_shape(&req));
    probe!("limit", "defaults", 1, s.fallback_window_limit());
    probe!("local", "call", 3, s.fallback_is_edit_local());
    let style = FontStyle::default();
    probe!("fallback", "call", 4, s.fallback("abc", &style, Lang(1)));
    probe!(
        "window",
        "call",
        15,
        s.fallback_window("abc", 1..2, &style, Lang(1))
    );
    probe!("boundaries", "call", 3, s.word_boundaries("abc", Lang(1)));
    probe!("capabilities", "call", 3, s.capabilities());

    let g = LineGlyph {
        glyph: run.glyphs[0],
        source: 1..3,
        face: 2,
        position: LayoutPoint {
            x: LayoutUnit::from_raw(-7),
            y: LayoutUnit::from_raw(29),
        },
    };
    probe!("glyph_eq", "line_value", 2, g == g.clone());
    probe!("glyph_hash", "line_value", 6, {
        let mut writes = Writes::default();
        g.hash(&mut writes);
        (hash(&g), writes.0)
    });
    let row = LineRecord {
        glyphs: vec![g],
        ..Default::default()
    };
    probe!("row_eq", "equal", 0, row == row.clone());
    let extension = LineSelectionExtension {
        source: 1..usize::MAX,
        advance: row.height,
    };
    probe!(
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
        character: 'a',
        source: 0..1,
        position: row.origin,
        width: row.height,
    };
    probe!("range_eq", "equal", 0, range == range.clone());
    let atomic = LineAtomic {
        node: NodeKey {
            index: 1,
            generation: 2,
        },
        source: 1..2,
        bounds: row.bounds(),
    };
    probe!("atomic_eq", "equal", 0, atomic == atomic.clone());
    probe!("bounds", "line_value", 0, row.bounds());
    let mut h = LinesHash::default();
    probe!("empty_hash", "hash", 0, LinesHash::default().finish());
    probe!("is_empty", "hash", 4, h.is_empty());
    let mut left = 10;
    probe!("add_glyphs", "credit", 2, {
        h.add_glyphs(&row, &mut left);
        left
    });
    probe!("add_part", "credit", 3, h.add_part(&row, &mut left));
    probe!("lines", "hash", 5, h.lines());
    probe!("finish", "hash", 4, h.finish());
    probe!(
        "of",
        "hash",
        1,
        LinesHash::of(std::slice::from_ref(&row)).finish()
    );
    probe!(
        "new",
        "hash",
        6,
        LineIntern::new(vec![row.clone()], &h).into_records()
    );
    probe!(
        "intern",
        "line_op",
        8,
        LineIntern::of(vec![row.clone()]).into_records()
    );
    let spare = LineIntern::of(vec![row.clone()]);
    probe!("take", "line_value", 5, spare.into_records());
    let arena = FragmentArena::default();
    let mut job = LineIntern::of(vec![row.clone()]);
    probe!(
        "offer",
        "owned_offer",
        0,
        arena.poll_lines(&mut job, &mut Budget::new(0))
    );
    let id = probe!(
        "poll",
        "owned_poll",
        0,
        arena.poll_lines(&mut job, &mut Budget::new(1))
    )
    .unwrap();
    probe!("records", "owned_records", 0, arena.lines(id));
    let mut job = LineIntern::of(vec![row]);
    probe!(
        "began",
        "line_value",
        3,
        arena.poll_lines(&mut job, &mut Budget::new(1))
    );
    probe!("drop", "owned_finish", 5, drop(job));
    probe!("release", "owned_finish", 3, {
        arena.release_lines(id);
        arena.lines(id).len()
    });
    let cache = InlineCacheSlot::default();
    probe!(
        "miss",
        "owned_cache",
        0,
        cache.with_if_present(|v: &mut Cache| v.0)
    );
    probe!(
        "init",
        "owned_cache",
        1,
        cache.with_or_init(|| Cache(7), |v| v.0)
    );
    probe!(
        "hit",
        "owned_cache",
        2,
        cache.with_if_present(|v: &mut Cache| v.0)
    );
}
