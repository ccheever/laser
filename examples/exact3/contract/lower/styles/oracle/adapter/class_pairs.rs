use contract_syntax::Attr;

pub fn encode(a: &[Attr], b: &[Attr]) -> Vec<u8> {
    let mut arms = vec![];
    for row in a.iter().chain(b) {
        arms.push(row.written as u8);
        arms.extend(u32::try_from(row.name.len()).unwrap().to_le_bytes());
        arms.extend(row.name.as_bytes());
    }
    arms
}

pub fn pairs(own: &[u8], a: &[Attr], b: &[Attr], grouped: bool) -> Vec<u32> {
    let mut picks = vec![0; 5 * (a.len() + b.len())];
    let used = cl_ffi::cl_styles_class_pairs(
        own,
        &encode(a, b),
        u32::try_from(a.len()).unwrap(),
        grouped,
        &mut picks,
    )
    .unwrap();
    crate::tags::record("class_pairs");
    assert_ne!(used, u32::MAX);
    picks.truncate(used as usize);
    picks
}
