// The same debug binary is linked separately against the stock crate and
// the K overlay. Catching panics here also checks post-refusal state.
use exact_layout::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn refuses(f: impl FnOnce()) {
    assert!(catch_unwind(AssertUnwindSafe(f)).is_err());
}

#[test]
fn bounds_and_precedence() {
    let p = ShapeParagraph::from(String::from("aé"));
    let mut input = ShapeInput {
        paragraph: p.clone(),
        target: 0..3,
        context: 0..3,
        font: FontId::default(),
        features: FeatureSetId(4),
        level: BidiLevel(1),
        script: Script(2),
        lang: Lang(3),
        metric_revision: 71,
    };
    let mut s = DeterministicShaper::default();
    let req = input.request();
    assert!(req.shared.unwrap().ptr_eq(&p));
    assert_eq!(req.paragraph, p.as_ref());
    assert_eq!(input.partial_cmp(&input), Some(std::cmp::Ordering::Equal));
    assert_eq!(s.poll_shape(&req), std::task::Poll::Ready(s.shape(&req)));
    assert!(s.collector().is_none());
    assert!(s.poll_text(&p).is_ready());
    assert_eq!(s.fallback_window_limit(), usize::MAX);
    for range in [2..3, 0..2, 1..4, 3..1] {
        input.target = range.clone();
        let req = input.request();
        assert!(!req.is_valid());
        refuses(|| {
            s.shape(&req);
        });
        refuses(|| {
            s.fallback_window(&p, range, &FontStyle::default(), Lang(0));
        });
    }
    input.target = 1..3;
    input.context = 2..3;
    refuses(|| {
        s.shape(&input.request());
    });
    input.context = 0..4;
    refuses(|| {
        s.shape(&input.request());
    });
    let mut too_wide = input.request();
    too_wide.target.end = usize::MAX;
    assert!(!too_wide.is_valid());
    // Context may end inside a scalar for shape, but not for validation.
    input.target = 0..1;
    input.context = 0..2;
    assert!(!input.request().is_valid());
    assert_eq!(s.shape(&input.request()).glyphs.len(), 1);
    let mut other = ShapeParagraph::default();
    other.push('a');
    other.push('é');
    assert_eq!(p, other);
    assert!(!other.ptr_eq(&p));
    assert_eq!(ShapeParagraph::with_capacity(2), "");
}

#[test]
fn hash_cursor_and_budget() {
    let mut hash = LinesHash::default();
    let g = LineGlyph {
        glyph: Glyph {
            id: 1,
            cluster: 0,
            advance: -0.,
            x_offset: 1.,
            y_offset: 2.,
        },
        face: 3,
        source: 0..1,
        position: Default::default(),
    };
    let mut changed = g.clone();
    changed.glyph.advance = 0.;
    assert_ne!(g, changed);
    let row = LineRecord {
        glyphs: vec![g],
        ..Default::default()
    };
    let mut left = usize::MAX;
    hash.add_glyphs(&row, &mut left);
    assert_eq!(left, usize::MAX - 1);
    let before = hash.finish();
    refuses(|| hash.add_glyphs(&LineRecord::default(), &mut left));
    assert_eq!(left, usize::MAX - 1);
    assert_eq!(before, hash.finish());
    assert!(hash.add_part(&row, &mut left));
    assert_eq!(left, usize::MAX - 3);
    refuses(|| {
        LineIntern::new(vec![], &hash);
    });
    assert_eq!(
        LineIntern::of(vec![row.clone()]).into_records(),
        Some(vec![row.clone()])
    );
    let arena = FragmentArena::default();
    let mut job = LineIntern::new(vec![row], &hash);
    let id = arena.poll_lines(&mut job, &mut Budget::new(1)).unwrap();
    let mut b = Budget::new(0);
    assert!(arena.poll_lines(&mut job, &mut b).is_none());
    let mut b = Budget::new(2);
    refuses(|| {
        arena.poll_lines(&mut job, &mut b);
    });
    assert_eq!((b.remaining, b.spent), (1, 1));
    let held = arena.lines(id);
    arena.release_lines(id);
    assert_eq!(held.len(), 1);
    refuses(|| {
        arena.lines(id);
    });
    refuses(|| arena.release_lines(id));
}

struct Cache<const KIND: usize>(u32);
impl<const KIND: usize> InlineCacheTable for Cache<KIND> {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self.0 += 1;
        self
    }
    fn close(self: Box<Self>, _: &FragmentArena) {}
}

#[test]
fn cache_call_order() {
    let c = InlineCacheSlot::default();
    assert_eq!(c.with_if_present(|x: &mut Cache<0>| x.0), None);
    assert_eq!(c.with_or_init(|| Cache::<0>(0), |x| x.0), 1);
    assert_eq!(c.with_if_present(|x: &mut Cache<0>| x.0), Some(2));
    assert_eq!(c.with_if_present(|x: &mut Cache<1>| x.0), None);
    refuses(|| {
        c.with_or_init(|| Cache::<1>(0), |_| ());
    });
    assert_eq!(c.with_or_init(|| panic!(), |x: &mut Cache<0>| x.0), 5);
}

#[test]
fn capacities_and_small_runs() {
    refuses(|| {
        ShapeParagraph::with_capacity(usize::MAX);
    });
    let mut p = ShapeParagraph::with_capacity(20_000);
    for _ in 0..20_000 {
        p.push('a');
    }
    let old = p.clone();
    p.push('é');
    assert_eq!(old, "a".repeat(20_000).as_str());
    assert_eq!(p, ShapeParagraph::from(format!("{}é", old.as_str())));
    let paragraph = "a".repeat(1 << 20);
    let req = ShapeRequest {
        paragraph: &paragraph,
        shared: None,
        target: 1..2,
        context: 0..paragraph.len(),
        font: FontId(0),
        level: BidiLevel(0),
        features: FeatureSetId(0),
        script: Script(0),
        lang: Lang(0),
    };
    let mut s = DeterministicShaper::default();
    for _ in 0..300 {
        assert_eq!(s.shape(&req).glyphs[0].cluster, 1);
    }
}

#[test]
fn unwinding_constructor_leaves_slot_empty() {
    let c = InlineCacheSlot::default();
    refuses(|| {
        c.with_or_init(|| -> Cache<0> { panic!("constructor") }, |_| ());
    });
    assert_eq!(c.with_if_present(|v: &mut Cache<0>| v.0), None);
    assert_eq!(c.with_or_init(|| Cache::<1>(22), |v| v.0), 23);
}

#[test]
fn shared_paragraph_across_storage_loans() {
    for before in [1, 2, 3, 4] {
        let s = format!("{}𐀀é", "x".repeat((1 << 20) - before));
        let mut p = ShapeParagraph::from(s.as_str());
        let hash = s
            .chars()
            .fold(0u64, |h, c| h.wrapping_mul(0x100000001b3) ^ u64::from(c));
        assert_eq!(p.hash(), hash);
        let old = p.clone();
        assert!(p.ptr_eq(&old));
        p.push('ß');
        assert!(!p.ptr_eq(&old));
        assert_eq!(old.as_str(), s);
        assert_eq!(p.as_str(), format!("{s}ß"));
    }
}

fn message(f: impl FnOnce()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(f)).expect_err("expected a refusal");
    if let Some(text) = payload.downcast_ref::<&str>() {
        return text.to_string();
    }
    *payload.downcast::<String>().unwrap()
}

#[test]
fn shape_diagnostics() {
    let mut s = DeterministicShaper::default();
    for (target, context) in [
        (2..3, 0..3),
        (0..2, 0..3),
        (3..1, 0..3),
        (1..3, 0..4),
        (2..3, 0..4),
        (1..3, 2..3),
        (1..3, 0..usize::MAX),
    ] {
        let req = ShapeRequest {
            paragraph: "aé",
            shared: None,
            target,
            context,
            font: FontId(0),
            level: BidiLevel(0),
            features: FeatureSetId(0),
            script: Script(0),
            lang: Lang(0),
        };
        let expected = message(|| {
            assert!(
                req.context.start <= req.target.start
                    && req.target.end <= req.context.end
                    && req.context.end <= req.paragraph.len()
            );
            let _ = &req.paragraph[req.target.clone()];
        });
        assert_eq!(
            message(|| {
                s.shape(&req);
            }),
            expected
        );
    }
}

#[test]
#[cfg(target_pointer_width = "64")]
fn borrowed_paragraph_beyond_cluster_limit() {
    // Zero-initialized so hosts can provide demand-zero pages. The test
    // touches only a few endpoints after the UTF-8 check.
    let max = u32::MAX as usize;
    let text = String::from_utf8(vec![0; max + 8]).unwrap();
    let mut s = DeterministicShaper::default();
    let style = FontStyle::default();
    assert_eq!(
        s.fallback(&text, &style, Lang(0)),
        vec![(0..text.len(), style.font.at_size(style.size))]
    );
    assert_eq!(
        s.fallback_window(&text, max..max + 6, &style, Lang(1))[0].0,
        0..6
    );
    let mut req = ShapeRequest {
        paragraph: &text,
        shared: None,
        target: max - 1..max,
        context: 0..text.len(),
        font: FontId(1),
        level: BidiLevel(0),
        features: FeatureSetId(0),
        script: Script(0),
        lang: Lang(0),
    };
    assert!(req.is_valid());
    let run = s.shape(&req);
    assert_eq!(run.glyphs[0].cluster, u32::MAX - 1);
    assert!(req.accepts(&run));
    req.target = max..max + 1;
    assert!(!req.is_valid());
    let run = s.shape(&req);
    assert_eq!(run.glyphs[0].cluster, u32::MAX);
    assert!(!req.accepts(&run));
    assert!(req.accepts_glyph(&run.glyphs[0], Some(0)));
    req.target = max + 1..max + 1;
    assert!(s.shape(&req).glyphs.is_empty());
    req.target.end += 1;
    assert_eq!(
        message(|| {
            s.shape(&req);
        }),
        message(|| {
            let _ = u32::try_from(max + 1).expect("paragraph exceeds cluster range");
        })
    );
}
