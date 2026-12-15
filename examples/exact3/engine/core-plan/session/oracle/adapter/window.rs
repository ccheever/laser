// Pack declared names and labels in the core-data field format.
// Preserve the book's row order and keep resource ids in the book.
fn window_schema(plan: &exact_plan::Plan, rows: &[usize]) -> (Vec<u8>, Vec<u64>) {
    fn counted(dst: &mut Vec<u8>, text: &str) {
        dst.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        dst.extend(text.as_bytes());
    }
    let mut dst = Vec::new();
    let mut ends = Vec::new();
    for &index in rows {
        let row = &plan.resources[index];
        dst.extend(plan.str(row.source).as_bytes());
        let cut = u32::try_from(dst.len()).unwrap();
        let fields = plan.type_(row.ty).fields;
        dst.extend(fields.len.to_le_bytes());
        for i in fields.iter() {
            let field = plan.field(i);
            let ty = plan.type_(field.ty);
            dst.push(ty.kind as u8);
            counted(&mut dst, plan.str(field.name));
            dst.extend(ty.fields.len.to_le_bytes());
            for choice in ty.fields.iter() {
                counted(&mut dst, plan.str(plan.field(choice).name));
            }
        }
        let end = u32::try_from(dst.len()).unwrap();
        ends.push((u64::from(cut)<<32) | u64::from(end));
    }
    (dst, ends)
}
