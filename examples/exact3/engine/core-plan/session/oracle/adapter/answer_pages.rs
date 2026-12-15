fn page_bytes(p: &exact_plan::Plan) -> Vec<u8> {
    let mut bytes=Vec::new();
    for row in &p.resource_pages {
        for word in [row.resource.0, row.cursor_ty.0, row.query_key_expr.offset, row.query_key_expr.len,
                     row.next_expr.offset, row.next_expr.len, row.max_pages as u32] {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
    }
    bytes
}
