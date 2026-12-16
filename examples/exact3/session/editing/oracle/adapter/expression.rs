fn name_row(dst: &mut Vec<u8>, kind: u8, fill: impl FnOnce(&mut Vec<u8>)) {
    dst.push(kind);
    let at = dst.len();
    dst.extend([0; 4]);
    fill(dst);
    let len = u32::try_from(dst.len() - at - 4).unwrap();
    dst[at..at + 4].copy_from_slice(&len.to_le_bytes());
}

fn name_expr(expr: &Expr, dst: &mut Vec<u8>) {
    use contract_syntax::TemplatePart;
    match expr {
        Expr::Str(text, _) => name_row(dst, 1, |b| b.extend(text.as_bytes())),
        Expr::Template(parts, _) => name_row(dst, 2, |b| {
            for part in parts {
                match part {
                    TemplatePart::Text(s) => name_row(b, 1, |b| b.extend(s.as_bytes())),
                    TemplatePart::Expr(_) => name_row(b, 0, |_| {}),
                }
            }
        }),
        Expr::Ternary(condition, yes, no, _) => name_row(dst, 3, |b| {
            for child in [condition, yes, no] {
                name_expr(child, b);
            }
        }),
        _ => name_row(dst, 0, |_| {}),
    }
}
