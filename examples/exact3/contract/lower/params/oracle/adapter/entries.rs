pub fn entry_errors(
    design: &exact_forma::Design,
    params: &[ParamToken],
    identities: &[String],
) -> Vec<(u32, u32, LowerError)> {
    let (rows, dst) = Resolver::new(params, identities).entries(design);
    rows.chunks_exact(4)
        .zip(&design.params)
        .filter(|(r, _)| r[0] == 3 || r[0] == 4)
        .map(|(r, e)| {
            (
                e.name.line,
                e.name.col,
                LowerError {
                    id: if r[0] == 3 {
                        "forma-param-ambiguous"
                    } else {
                        "forma-param-twice"
                    },
                    message: String::from_utf8(dst[r[2] as usize..r[3] as usize].to_vec()).unwrap(),
                    span: Span::default(),
                },
            )
        })
        .collect()
}

pub fn unknown(
    design: &exact_forma::Design,
    params: &[ParamToken],
    identities: &[String],
    source_id: u32,
) -> Vec<LowerError> {
    let (rows, dst) = Resolver::new(params, identities).entries(design);
    rows.chunks_exact(4)
        .zip(&design.params)
        .filter(|(r, _)| r[0] == 1)
        .map(|(r, e)| LowerError {
            id: "forma-param-unknown",
            message: String::from_utf8(dst[r[2] as usize..r[3] as usize].to_vec()).unwrap(),
            span: Span::at(
                e.name.line,
                e.name.col,
                e.name.col + e.name.value.len() as u32,
                source_id,
            ),
        })
        .collect()
}
