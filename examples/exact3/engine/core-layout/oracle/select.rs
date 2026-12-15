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

pub fn option_case(kind: LayoutKind, native: bool, live: bool, current: &str, items: &[(bool, &str, &str)]) -> Vec<u32> {
    let mut d = crate::inspectable_driver();
    d.begin();
    let root = SlotId::initial(1);
    let mut ids = Vec::new();
    if live {
        assert!(d.mount(root, None, LayoutKind::Select, &ComputedStyle::default(), "", None).unwrap());
        let key = d.nodes.find(&crate::slot_key(root)).unwrap().key.unwrap();
        let before = d.releafed.len();
        d.refresh_select(root, key);
        assert_eq!(d.releafed.len(), before + 1);
        d.reservations.insert(root, Rc::from(current));
        for (i, &(present, title, reserved)) in items.iter().enumerate() {
            let id = SlotId::initial(2+i as u32);
            ids.push(id);
            if present {
                assert!(d.mount(id, None, LayoutKind::Text, &ComputedStyle::default(), title, None).unwrap());
                d.reservations.insert(id, Rc::from(reserved));
            }
        }
        d.nodes.find_mut(&crate::slot_key(root)).unwrap().captions = Some(Rc::new(ids));
    }
    d.native_button_sizing = native;
    let mut result = vec![0];
    if let Some(s) = d.option_labels(root,kind) {
        result[0] = 1;
        result.extend(s.bytes().map(u32::from));
    }
    while d.rollback().is_none() {}
    result
}
