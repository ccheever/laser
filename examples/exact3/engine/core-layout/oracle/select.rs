// The feature-gated file is included byte for byte in the reference.
#[cfg(not(exact_select_control))]
#[path = "leaf/select.rs"]
mod select_cases;
pub fn select_case(minimum: i32, text: &str) -> [u32; 2] {
    let src = TextSource::default();
    let size = font_size(LayoutKind::Select, &ComputedStyle::default());
    let font = MeasureFont {
        size,
        typography: None,
        runs: None,
    };
    let leaf = CoreLeaf::with_natural(
        LayoutKind::Select,
        DriverText::default(),
        Some(Rc::from(text)),
        size,
        None,
        None,
        Rc::new(RefCell::new(src.clone())),
        Rc::default(),
    );
    let widest = leaf.reservation_bounds(&src, font).unwrap().unwrap().0;
    let width = leaf.select_width(minimum, font).unwrap();
    assert_eq!(leaf.select_width(0, font).unwrap(), width);
    [widest as u32, width as u32]
}
