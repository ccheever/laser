pub(super) fn check_write(
    write: &CollectionWrite,
    args: &[Expr],
    scope: &Scope,
    shapes: &Shapes,
    site: Span,
    shadow: impl FnOnce(super::Ref) -> (&'static str, Span),
) -> Result<(), TypeError> {
    let mut v = write_input::Loan::new(write, args, scope, shapes);
    let mut shadow = Some(shadow);
    loop {
        let (code, message) = ask(
            k::ct_collections_write,
            &v.p,
            &v.pool,
            &write.target,
            v.name,
            v.key,
        );
        let (id, at) = match code {
            0 => return Ok(()),
            0xf0000000 => {
                let (kind, at) = shadow.take().unwrap()(scope.lookup(&write.target).unwrap().0);
                v.shadow(kind, at);
                continue;
            }
            0xf0000001 => {
                v.inferred(&infer(&args[0], scope, shapes)?);
                continue;
            }
            0xf0000002 | 0xf0000003 => {
                let Expr::Call(shape, fields, at) = &args[0] else {
                    unreachable!()
                };
                let mode = if code == 0xf0000002 {
                    records::Fields::Add(v.key)
                } else {
                    records::Fields::Put
                };
                return records::infer_fields(shape, fields, *at, scope, shapes, mode).map(|_| ());
            }
            0xf0000004 => {
                return records::infer_fields(
                    &v.decl.unwrap().shape,
                    &args[1..],
                    write.op_span,
                    scope,
                    shapes,
                    records::Fields::Set(v.key),
                )
                .map(|_| ())
            }
            1 | 2 => ("type-write-target", write.target_span),
            3 => ("lower-collection-served-write", site),
            4 => ("type-write-result-name", write.result.as_ref().unwrap().1),
            5 => ("type-write-argument", site),
            6 => ("type-write-remove-key", args[0].span()),
            7 => ("type-write-add-key", args[0].span()),
            8 => {
                let Expr::Call(_, fields, _) = &args[0] else {
                    unreachable!()
                };
                ("type-write-add-key", fields[0].span())
            }
            9 => ("type-write-record", args[0].span()),
            10 | 13 => ("type-write-set-field", write.op_span),
            11 => ("type-write-set-key", write.op_span),
            12 => ("type-write-set-key", args[0].span()),
            i => ("type-write-set-field", args[(i - 14) as usize].span()),
        };
        return err(id, message, at);
    }
}
