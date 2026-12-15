pub fn leaf_policy(kind: LayoutKind) -> [u32; 2] {
    let source = Rc::new(RefCell::new(TextSource::default()));
    let leaf = CoreLeaf::with_natural(
        kind,
        DriverText::default(),
        None,
        font_size(kind, &ComputedStyle::default()),
        None,
        None,
        source,
        Rc::default(),
    );
    [
        crate::CoreLayoutDriver::is_measured_leaf(kind) as u32,
        leaf.natural_block_is_final() as u32,
    ]
}
