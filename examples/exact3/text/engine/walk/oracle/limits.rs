
#[test]
fn te_walk_limit_probe() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let mut sh = DeterministicShaper { em: 10. };
    let mut p = Prepared::new(&Items::plain("a b"), &[TextStyle::default()], Settings::default(), &mut sh).unwrap();
    let offer = LineOffer::width(LayoutUnit::from_raw(3000));
    for cell in [p.flow.cells.len(), u32::MAX as usize, (u32::MAX as usize)+1, usize::MAX] {
        let mut cursor = LineCursor { cell };
        assert!(p.next_line_exact(&mut cursor, offer, &mut sh).is_none());
        assert_eq!(cursor.cell, cell);
        assert!(p.next_line_fast(&mut cursor, offer).is_none());
        assert_eq!(cursor.cell, cell);
    }
    // A malformed provider is private to this probe. An invalid uniform
    // height must fail before the missing break or the first callback.
    for nan in [false, true] {
        let core = std::rc::Rc::make_mut(&mut p.core);
        core.breaks.clear();
        core.metrics.clear();
        if nan { core.strut.ascent = f32::NAN; }
        let mut visits = 0;
        let failure = catch_unwind(AssertUnwindSafe(|| {
            p.walk_line_ranges(offer, None, |_| visits += 1)
        })).unwrap_err();
        let message = failure.downcast_ref::<String>().map(String::as_str)
            .or_else(|| failure.downcast_ref::<&str>().copied()).unwrap();
        assert_eq!(visits, 0);
        assert_eq!(message, if nan { "defined layout length: NanInput" } else {
            "index out of bounds: the len is 0 but the index is 0"
        });
    }
}
