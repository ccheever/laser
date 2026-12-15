// Fixed stack loans for a homogeneous number list. On mixed input,
// discard the cursor and use the canonical reader on the entire list.
fn number_pages(
    table: &ParamSchema, kind: u32, name: &[u8], ty: u32, v: &exact_plan::Value,
) -> Option<(u32, u32)> {
    let exact_plan::Value::List(items) = v else { return None };
    let total = u32::try_from(items.len()).ok()?;
    let mut cursor = [0; 3];
    let mut page = [0; 256];
    let mut iter = items.iter();
    loop {
        let mut len = 0;
        for value in iter.by_ref().take(page.len()) {
            let exact_plan::Value::Number(n) = value else { return None };
            page[len] = n.to_bits();
            len += 1;
        }
        let status = native::ffi::cp_session_number_page(
            kind, ty, total, name, &table.rows, &page[..len], &mut cursor,
        ).unwrap();
        assert_ne!(status, 8);
        if cursor[0] == total || len == 0 || cursor[0] == 0 {
            return Some((status, cursor[2]));
        }
    }
}
