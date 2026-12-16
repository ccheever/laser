use exact_kernel_style::NodeType;

// Return a static borrow only when the runtime K ordinal and payload
// agree with the typed projection of that same immutable K generation.
fn descriptor(name: &str, id: u32, tag: bool) -> (&'static str, &'static [u8]) {
    let mut payload = [0; 512];
    let n = if tag {
        crate::cl_ffi::cl_hint_tag(name.as_bytes(), &mut payload)
    } else {
        crate::cl_ffi::cl_tags_entry(id, &mut payload)
    }
    .unwrap() as usize;
    let row = if id >= STYLE_OFFSET {
        STYLE_ENTRIES[(id - STYLE_OFFSET) as usize]
    } else {
        (NAMES[id as usize], DESCRIPTORS[id as usize])
    };
    assert_eq!(row, (name, &payload[..n]));
    row
}
