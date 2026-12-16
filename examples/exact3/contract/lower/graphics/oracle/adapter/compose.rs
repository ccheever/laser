    pub(crate) fn compose_animation(
        &self,
        attrs: &[Attr],
    ) -> Result<Option<Vec<Attr>>, LowerError> {
        let mut text = String::new();
        let mut a = vec![];
        for attr in attrs {
            a.extend([
                u32::try_from(text.len()).expect("graphics offset exceeds u32"),
                u32::try_from(attr.name.len()).expect("graphics offset exceeds u32"),
            ]);
            text.push_str(&attr.name);
            let start = text.len();
            let kind = match &attr.value {
                Expr::Str(v, _) => {
                    text.push_str(v);
                    1
                }
                Expr::Number(v, _) => {
                    let mut buf = [0; 512];
                    let end = cl_ffi::cl_svg_numeric_part(v.to_bits(), &mut buf).unwrap();
                    text.push_str(std::str::from_utf8(&buf[..end as usize]).unwrap());
                    1
                }
                Expr::Ternary(_, _, no, _) if matches!(no.as_ref(), Expr::None(_)) => 2,
                _ => 0,
            };
            a.extend([
                kind,
                u32::try_from(start).expect("graphics offset exceeds u32"),
                u32::try_from(text.len() - start).expect("graphics offset exceeds u32"),
                attr.written as u32,
            ]);
        }
        let mut work = vec![0; 2 * attrs.len()];
        let mut plan = [0; 27];
        let size = 17 * 9 + text.len() * 2;
        let mut base = vec![0.; size];
        let mut row = vec![0.; size];
        let mut patch = vec![0.; size];
        let mut dst = vec![0; text.len() + 512];
        let code = loop {
            let code = cl_ffi::cl_svg_compose_animation(
                text.as_bytes(),
                &a,
                &mut work,
                &mut plan,
                &mut base,
                &mut row,
                &mut patch,
                &mut dst,
            )
            .unwrap();
            if code != u64::MAX {
                break code;
            }
            dst.resize({ let n = dst.len(); assert!(n < u32::MAX as usize, "graphics buffer at the u32 limit"); n.saturating_mul(2).max(1).min(u32::MAX as usize) }, 0);
        };
        let kind = (code >> 32) as usize;
        let s = std::str::from_utf8(&dst[..(code & 0xffff_ffff) as usize]).unwrap();
        if kind == 0 {
            return Ok(None);
        }
        if kind >= 3 {
            return err("lower-animation-longhand", s, attrs[kind - 3].span);
        }
        let span = attrs[plan[0] as usize].span;
        let mut value = if kind == 1 {
            Expr::Str(s.into(), span)
        } else {
            let mut parts = vec![];
            for p in plan[3..].chunks_exact(3) {
                if !parts.is_empty() {
                    parts.push(TemplatePart::Text(" ".into()))
                }
                let t = &s[p[1] as usize..p[2] as usize];
                parts.push(if p[0] == 0 {
                    TemplatePart::Text(t.into())
                } else {
                    TemplatePart::Expr(materialize_choices(&attrs[p[0] as usize - 1].value, t))
                });
            }
            Expr::Template(parts, span)
        };
        if plan[1] != u32::MAX {
            let Expr::Ternary(cond, yes, _, at) = &attrs[plan[1] as usize].value else {
                unreachable!()
            };
            value = Expr::Ternary(cond.clone(), yes.clone(), Box::new(value), *at)
        }
        let mut result = attrs
            .iter()
            .zip(work.chunks_exact(2))
            .filter(|(_, p)| p[0] == u32::MAX)
            .map(|(a, _)| a.clone())
            .collect::<Vec<_>>();
        result.push(Attr {
            name: "animation".into(),
            span,
            written: plan[2] != 0,
            value,
        });
        Ok(Some(result))
    }
}

fn materialize_choices(value: &Expr, initial: &str) -> Expr {
    let mut pending = vec![value];
    let mut kinds = vec![];
    let mut nodes = vec![];
    while let Some(e) = pending.pop() {
        nodes.push(e);
        kinds.push(match e {
            Expr::None(_) => 1,
            Expr::Ternary(_, yes, no, _) => {
                pending.extend([no.as_ref(), yes.as_ref()]);
                2
            }
            _ => 0,
        });
    }
    let mut commands = vec![0; kinds.len()];
    assert!(cl_ffi::cl_svg_unset_as(&kinds, &mut commands).unwrap());
    let mut built = vec![];
    for cmd in commands {
        let e = nodes[(cmd / 4) as usize];
        let v = match cmd % 4 {
            0 => e.clone(),
            2 => Expr::Str(initial.into(), e.span()),
            3 => {
                let Expr::Ternary(cond, _, _, at) = e else {
                    unreachable!()
                };
                Expr::Ternary(
                    cond.clone(),
                    Box::new(built.pop().unwrap()),
                    Box::new(built.pop().unwrap()),
                    *at,
                )
            }
            _ => unreachable!(),
        };
        built.push(v)
    }
    built.pop().unwrap()
}
