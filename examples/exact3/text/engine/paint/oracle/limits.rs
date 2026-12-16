#[path = "adapter/index.rs"]
mod indices;
use indices::{paint_index, paint_optional};
use std::panic::catch_unwind;

#[test]
fn last_end_and_absent_row() {
    let last = u32::MAX as usize;
    assert_eq!(paint_index(0), 0);
    assert_eq!(paint_index(last), u32::MAX);
    assert_eq!(paint_optional(None), u32::MAX);
    assert_eq!(paint_optional(Some(last - 1)), u32::MAX - 1);
    assert_eq!(paint_optional(Some(0)), 0);
}

#[test]
#[should_panic(expected = "paint index collides with absent row")]
fn sentinel_alias() {
    paint_optional(Some(u32::MAX as usize));
}

#[test]
#[should_panic(expected = "paint index exceeds the K binding")]
fn width_before_sentinel() {
    paint_optional(Some(u32::MAX as usize + 1));
}

#[test]
fn refusal_preserves_publication() {
    for n in [u32::MAX as usize + 1, usize::MAX] {
        let mut rows = vec![7];
        assert!(catch_unwind(std::panic::AssertUnwindSafe(|| rows.push(paint_index(n)))).is_err());
        assert_eq!(rows, [7]);
    }
}

use engine_k as k;

#[test]
fn end_bounds_and_refusal_order() {
    let max = u32::MAX;
    for (start, first, fit, end) in [(1, 0, 1, 1), (0, 1, 0, 1), (0, 0, 2, 1), (max, 0, max, 0)] {
        assert!(matches!(
            k::te_end_open(start, first, fit, end, true, true, true, false),
            Err(k::LaserError::ContractViolation)
        ));
    }
    let mut s = k::te_end_open(max - 1, max - 1, max, max, true, true, false, false).unwrap();
    assert_eq!(k::te_end_read(&s).unwrap(), max);
    assert!(matches!(
        k::te_end_finish(&s, 0, false, 0, 0),
        Err(k::LaserError::ContractViolation)
    ));
    let mut row = k::TeFlowSlot {
        index: max,
        byte: 0,
        packed: 65,
    };
    // Wrong slot, wrong trim, both. No charge or edit on any refusal.
    for (index, trim) in [(max, 0), (max - 1, 1), (max, max)] {
        row.index = index;
        assert_eq!(k::te_end_tick(&mut s, row, trim).unwrap(), -1);
        assert_eq!((s.phase, s.fit, s.places, s.stepped), (0, max, max, 0));
    }
    row.index = max - 1;
    for cost in [1, 2, 0] {
        assert_eq!(k::te_end_tick(&mut s, row, 0).unwrap(), cost);
    }
    assert_eq!(k::te_end_finish(&s, 0, false, 0, 0).unwrap(), max - 1);
    assert_eq!(k::te_end_tick(&mut s, row, 0).unwrap(), -1);
}

#[test]
fn maximum_search_and_invalid_cursor() {
    let max = u32::MAX;
    for descending in [true, false] {
        let mut q = k::te_paint_search(max).unwrap();
        for _ in 0..32 {
            assert!(k::te_cluster_probe(&mut q, u32::from(descending), 1, descending).unwrap());
        }
        assert_eq!((q.lo, q.at, q.hi), (max, max, max));
        assert!(!k::te_cluster_probe(&mut q, 0, 1, descending).unwrap());
    }
    for (lo, at, hi) in [(0, 0, 0), (1, 0, 2), (1, 2, 2), (max, 0, 1)] {
        let mut q = k::TePaintSearch { lo, at, hi };
        assert!(!k::te_paint_probe(&mut q, max, max).unwrap());
        assert!(!k::te_cluster_probe(&mut q, 0, 0, false).unwrap());
        assert_eq!((q.lo, q.at, q.hi), (lo, at, hi));
    }
}

#[test]
fn cache_rejection_preserves_rows() {
    let max = u32::MAX;
    let mut cache = k::TePaintCache {
        covered: 1,
        last: 2,
        glyphs: max - 1,
        ..Default::default()
    };
    for (valid, start, end, lo, hi) in [
        (0, 1, 2, 0, 1),
        (1, 0, 2, 0, 1),
        (1, 1, 1, 0, 1),
        (1, 1, 3, 0, 1),
        (1, 1, 2, 1, 0),
        (1, 1, 2, 0, 2),
        (0, 2, 0, max, 0),
    ] {
        let seg = k::TePaintSegment {
            start,
            end,
            valid,
            edges: 0,
        };
        assert!(!k::te_simple_accept(false, &mut cache, &mut [], 4, lo, hi, seg, 1., 1.).unwrap());
        assert_eq!(
            (cache.count, cache.covered, cache.glyphs, cache.head.run),
            (0, 1, max - 1, 0)
        );
    }
    let seg = k::TePaintSegment {
        start: 1,
        end: 2,
        valid: 1,
        edges: 0,
    };
    assert!(k::te_simple_accept(false, &mut cache, &mut [], 4, max - 1, max, seg, 1., 1.).unwrap());
    assert_eq!(
        (cache.count, cache.covered, cache.glyphs, cache.head.run),
        (1, 2, max, 4)
    );
    assert!(matches!(
        k::te_simple_span(&cache, &[], 1),
        Err(k::LaserError::ContractViolation)
    ));
    assert_eq!(k::te_simple_order(max - 1, max, 1).unwrap(), 0);
    assert!(matches!(
        k::te_simple_order(max, max, 1),
        Err(k::LaserError::ContractViolation)
    ));
}
