fn fp_visit(e: &contract_syntax::Expr, motion: bool) -> (Vec<u32>, Vec<u8>) {
    use contract_syntax::{Expr, TemplatePart};
    let mut b = crate::fp::Packet::new(0);
    let rows: Vec<_> = e
        .walk()
        .map(|node| {
            let arity = node.operands().count().try_into().unwrap();
            let mut parts = 0;
            let tag = match node {
                Expr::Str(s, _) => {
                    let id = b.string(s);
                    parts = b.list(&[id]);
                    1
                }
                Expr::Template(items, _) => {
                    let texts: Vec<_> = items
                        .iter()
                        .filter_map(|p| match p {
                            TemplatePart::Text(s) => Some(b.string(s)),
                            TemplatePart::Expr(_) => None,
                        })
                        .collect();
                    parts = b.list(&texts);
                    2
                }
                Expr::Ternary(..) => 3,
                Expr::Match { .. } => 4,
                Expr::List(..) => 5,
                _ => 0,
            };
            cli_k::CliFpOperand { tag, arity, parts }
        })
        .collect();
    let mut ids = vec![0; rows.len()];
    let mut bytes = vec![0; b.0.len()];
    let n = cli_k::cli_fp_visit(&rows, &b.0, motion, &mut ids, &mut bytes).unwrap();
    ids.truncate(usize::try_from(n).unwrap());
    (ids, bytes)
}
fn strings(e: &contract_syntax::Expr, out: &mut Vec<String>) {
    let (ends, bytes) = fp_visit(e, false);
    let mut start = 0;
    for end in ends {
        out.push(
            std::str::from_utf8(&bytes[start..end as usize])
                .unwrap()
                .to_owned(),
        );
        start = end as usize;
    }
}
fn literal_spans(e: &contract_syntax::Expr, out: &mut Vec<contract_syntax::Span>) {
    let (ids, _) = fp_visit(e, true);
    let spans: Vec<_> = e.walk().map(|x| x.span()).collect();
    out.extend(ids.into_iter().map(|i| spans[i as usize]));
}
