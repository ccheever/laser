#[path = "path_input.rs"]
mod path_input;
/// One component of a checked route path.
pub enum PathPart<'a> {
    /// Literal bytes.
    Text(String),
    /// Value encoded as a route segment.
    Segment(&'a Expr),
    /// Value encoded as a query component.
    Query(&'a Expr),
}
/// Validate and order path pieces, retaining the source expressions.
pub fn expand_path<'a>(
    args: &'a [Expr],
    span: Span,
    scope: &Scope,
    s: &Shapes,
) -> Result<Vec<PathPart<'a>>, TypeError> {
    let mut loan = path_input::Loan::new(args, s);
    let mut h = vec![0; 1024];
    let mut dst = vec![0; 512];
    loop {
        let word = k::ct_routes_expand_path(
            &loan.p,
            loan.name.as_bytes(),
            loan.args.as_bytes(),
            loan.kinds.as_bytes(),
            loan.table.as_bytes(),
            &mut h,
            &mut dst,
        )
        .unwrap();
        if word == u64::MAX {
            h.resize(h.len() * 2, 0);
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        let code = (word >> 32) as u32;
        let at = (code / 8) as usize;
        let payload = &dst[..word as u32 as usize];
        if code == 0 {
            let mut out = vec![];
            let mut rest = payload;
            while !rest.is_empty() {
                let n = u32::from_le_bytes(rest[1..5].try_into().unwrap()) as usize;
                match rest[0] {
                    0 => {
                        out.push(PathPart::Text(
                            String::from_utf8(rest[5..5 + n].to_vec()).unwrap(),
                        ));
                        rest = &rest[5 + n..];
                    }
                    1 => {
                        out.push(PathPart::Segment(&args[n]));
                        rest = &rest[5..];
                    }
                    2 => {
                        out.push(PathPart::Query(path_input::value(&args[n])));
                        rest = &rest[5..];
                    }
                    _ => unreachable!(),
                }
            }
            return Ok(out);
        }
        let (id, site) = match code % 8 {
            1 => ("route-unknown", span),
            2 => ("route-query-duplicate", args[at].span()),
            3 => ("type-argument", args[at].span()),
            4 => ("type-argument", path_input::value(&args[at]).span()),
            5 => ("route-query-unknown", args[at].span()),
            6 => {
                let t = infer(path_input::value(&args[at]), scope, s)?;
                loan.reply(at, &t);
                continue;
            }
            _ => unreachable!(),
        };
        return err(id, String::from_utf8(payload.to_vec()).unwrap(), site);
    }
}
