use crate::{
    ag::{ask, k, tag},
    checks, ids, infer, Scope, Shapes, Ty, TypeError,
};
use contract_syntax::{Expr, File, Span};
#[path = "tag_input.rs"]
mod input;
pub(crate) fn register_names(f: &File, s: &mut Shapes) -> Result<(), TypeError> {
    for decl in &f.enums {
        let name = &decl.name;
        let p = [
            0,
            s.map.contains_key(name) as u32,
            s.tagged_enums.contains_key(name) as u32,
            0,
            0,
        ];
        let (code, message) = ask(k::ct_ag_variant, &p, name, "", "", "");
        if code != 0 {
            return Err(TypeError {
                id: "type-duplicate-enum",
                message,
                span: decl.span,
            });
        }
        s.tagged_enums.insert(name.clone(), vec![]);
    }
    Ok(())
}
fn check_cycles(f: &File, s: &Shapes) -> Result<(), TypeError> {
    let (p, pool, spans) = input::graph(f, s);
    let mut stack = vec![0; 3 * p[0] as usize];
    let mut buf = vec![0; 256];
    loop {
        let word = k::ct_ag_cycles(&p, pool.as_bytes(), &mut stack, &mut buf).unwrap();
        if word == 0 {
            return Ok(());
        }
        if word == u64::MAX {
            buf.resize(buf.len() * 2, 0);
            continue;
        }
        buf.truncate(word as u32 as usize);
        return Err(TypeError {
            id: "type-enum-recursive",
            span: spans[(word >> 32) as usize - 1],
            message: String::from_utf8(buf).unwrap(),
        });
    }
}
pub(crate) fn declare(file: &File, s: &mut Shapes) -> Result<(), TypeError> {
    check_cycles(file, s)?;
    for decl in &file.enums {
        let sizes: Vec<_> = decl
            .variants
            .iter()
            .map(|v| v.fields.len() as u32)
            .collect();
        let mut z = vec![0; 2 * (sizes.len() + sizes.iter().map(|n| *n as usize).sum::<usize>())];
        let n = k::ct_ag_plan(&sizes, &mut z).unwrap() as usize;
        let mut result = vec![];
        for row in z[..n].chunks_exact(2) {
            let v = &decl.variants[row[0] as usize];
            if row[1] == u32::MAX {
                result.push((v.name.clone(), vec![]));
                continue;
            }
            let field = &v.fields[row[1] as usize];
            let (_, holder) = ask(
                k::ct_ag_variant,
                &[1, 0, 0, 0, 0],
                &decl.name,
                &v.name,
                &field.name,
                "",
            );
            let t = s.resolve_value(&field.ty, &holder)?;
            result.last_mut().unwrap().1.push((field.name.clone(), t));
        }
        s.tagged_enums.insert(decl.name.clone(), result);
    }
    Ok(())
}
pub(crate) fn infer_variant(
    name: &str,
    v: &str,
    args: &[Expr],
    span: Span,
    scope: &Scope,
    s: &Shapes,
) -> Result<Ty, TypeError> {
    let (mut p, pool, fields) = input::rows(s, name, 5, args.len());
    let mut response = String::new();
    loop {
        let (code, message) = ask(k::ct_ag_variant, &p, name, v, &pool, &response);
        let i = p[3] as usize;
        let id = match code {
            0 => return Ok(Ty::TaggedEnum(name.to_owned())),
            2 => "type-unknown-enum",
            3 => "type-unknown-variant",
            4 => "type-arity",
            5 => "type-argument",
            _ => {
                let want = fields[(code - 32) as usize];
                let have = infer(&args[i], scope, s)?;
                if checks::accepts_expr(want, &args[i], &have, scope, s) {
                    p[3] += 1;
                } else {
                    p[0] = 6;
                    response = have.to_string();
                    p[4] = response.len() as u32;
                    response.push_str(&ids::mismatch_hint(want, &have));
                }
                continue;
            }
        };
        return Err(TypeError {
            id,
            message,
            span: if code == 5 { args[i].span() } else { span },
        });
    }
}
impl Shapes {
    /// Physical payload fields in the declared tagged record.
    pub fn enum_record_fields(&self, name: &str) -> Option<Vec<(String, Ty)>> {
        let (mut p, pool, fields) = input::rows(self, name, 4, 0);
        let mut tags = vec![];
        loop {
            let (code, tag) = ask(k::ct_ag_variant, &p, name, "", &pool, "");
            match code {
                1 => break,
                2 => return None,
                0 => tags.push(tag),
                _ => unreachable!(),
            }
            p[3] += 1;
        }
        let mut out = vec![];
        p[0] = 3;
        p[3] = 0;
        let mut values = Some(tags);
        loop {
            let (code, label) = ask(k::ct_ag_variant, &p, name, "", &pool, "");
            let t = match code {
                1 => break,
                0 => Ty::Enum(values.take().unwrap()),
                _ => fields[(code - 32) as usize].clone(),
            };
            out.push((label, t));
            p[3] += 1;
        }
        Some(out)
    }
    /// First field offset after the discriminant and preceding payloads.
    pub fn enum_variant_offset(&self, name: &str, v: &str) -> Option<usize> {
        let (p, pool, _) = input::rows(self, name, 2, 0);
        let (code, _) = ask(k::ct_ag_variant, &p, name, v, &pool, "");
        (code != 0).then_some(code as usize)
    }
}
