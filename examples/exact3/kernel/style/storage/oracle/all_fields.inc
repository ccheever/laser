// Make every bit pending, including defaults and an unmodified clone.
// This checks the actual adapter loans against RowValue::PartialEq.
fn storage_compare_all() {
    use exact_kernel_style::{StyleMask, StyleValue};
    let mut base = StyleProps::default();
    base.mask = StyleMask::ALL;
    let mut a = variant(false);
    let mut b = variant(true);
    a.mask = StyleMask::ALL;
    b.mask = StyleMask::ALL;
    a.translate.x = -0.;
    b.translate.y = f32::NAN;
    b.z_index = Some(-7);
    b.opacity = f32::NAN;
    b.rare.grid_column = exact_kernel_style::GridPlacement::parse("span 2").unwrap();
    b.rare.grid_template_rows = exact_kernel_style::GridTracks::parse("[x] 2px 1fr").unwrap();
    for (id, css) in [
        (Id::BoxShadow, "1px 2px 4px red"),
        (Id::BackgroundImage, "linear-gradient(red, blue)"),
        (Id::Transform, "scale(2)"),
        (Id::Filter, "blur(2px)"),
        (Id::Transition, "opacity 1s ease-in"),
        (Id::PositionTryFallbacks, "flip-block"),
    ] {
        b.set_dynamic(id, &StyleValue::Text(css.into())).unwrap();
    }
    b.written = a.written;
    for (x, y) in [(&base, &base), (&base, &a), (&a, &b), (&b, &a), (&b, &b)] {
        let changed = x.changed_mask(y);
        for id in Id::ALL {
            assert_eq!(changed.has(id), x.get(id) != y.get(id), "{id:?}");
        }
    }
}
