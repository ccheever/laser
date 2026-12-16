// Compiled against stock and adapted copies. Saving holds one additional
// reference to the same mask until restore, even if current is replaced.
fn clip_growth(depth: usize) {
    use std::rc::Rc;
    let mut stack = ClipStack::new(1024, 1024);
    let id = Transform::identity();
    let rule = FillRule::NonZero;
    stack.clip(&Path::round_rect(0., 0., 1024., 1024., [128.; 4]), rule, id);
    let ClipState::Mask(mask) = &stack.current else {
        panic!("expected sparse mask")
    };
    let original = Rc::clone(mask);
    let initial = Rc::strong_count(&original);
    for _ in 0..depth {
        stack.save();
    }
    assert_eq!(Rc::strong_count(&original), initial + depth);
    stack.current = ClipState::Unclipped;
    for _ in 0..depth {
        stack.restore();
    }
    stack.restore();
    let ClipState::Mask(mask) = &stack.current else {
        panic!("restore lost mask")
    };
    assert!(Rc::ptr_eq(&original, mask));
    assert_eq!(Rc::strong_count(&original), initial);
    let shape = rasterize(&Path::rect(0., 0., 1024., 1024.), rule, id, 1024, 1024);
    let result = stack.apply(shape);
    let mut hash = 0u64;
    for s in &result.spans {
        for v in [s.x, s.y, s.width]
            .into_iter()
            .chain(s.bytes.iter().copied().map(u32::from))
        {
            hash = hash.wrapping_mul(0x100000001b3) ^ u64::from(v);
        }
    }
    println!("clip {depth} {} {hash:016x}", result.spans.len());
}
