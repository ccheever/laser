//! Loan syntax, schema and binding bytes. Publish the candidate only
//! after K returns canonical Plan bytes for the whole declaration.
use crate::{
    dt::{ask, k},
    schema_input::{namespaces, source, Loan, Tree},
    Shapes, TypeError,
};
use contract_syntax::File;

pub(crate) fn declare(file: &File, shapes: &mut Shapes) -> Result<(), TypeError> {
    let refs = file
        .names
        .vnext()
        .map_or(&[][..], |v| v.refinements.as_slice());
    for d in file.data_decls() {
        let (p, b) = namespaces(shapes);
        let (code, msg) = ask(k::ct_data_start, &p, d.name.as_bytes(), &b, "", &[]);
        let holder = String::from_utf8(msg).unwrap();
        if code != 0 {
            return Err(TypeError {
                id: "type-duplicate-data",
                message: holder,
                span: d.span,
            });
        }
        let ty = shapes.resolve_value(&d.ty, &holder)?;
        let mut q = Loan::new(0, &d.name, &ty, shapes, refs);
        source(&mut q, d);
        let path = d.loaded.as_ref().map_or("", |v| v.display_path.as_str());
        let (mode, msg) = ask(
            k::ct_data_source,
            &q.p,
            d.path.as_bytes(),
            &q.names,
            path,
            &[],
        );
        let display = String::from_utf8(msg).unwrap();
        if mode >= 3 {
            let (id, span) = match mode {
                3 => ("data-nested-option", d.ty.span()),
                4 => ("data-unresolved-path", d.path_span),
                5 => ("data-text-type", d.ty.span()),
                6 => ("data-file-too-large", d.path_span),
                _ => unreachable!(),
            };
            return Err(TypeError {
                id,
                message: display,
                span,
            });
        }
        q.p[0] = mode;
        let mut tree = Tree::default();
        let input = match mode {
            0 => {
                let (code, bytes) = ask(
                    k::ct_data_json,
                    &[],
                    d.loaded.as_ref().unwrap().text.as_bytes(),
                    &display,
                    "",
                    &[],
                );
                if code != 0 {
                    let id = [
                        "",
                        "data-invalid-json",
                        "data-duplicate-key",
                        "data-too-deep",
                        "data-type-mismatch",
                    ][code as usize];
                    return Err(TypeError {
                        id,
                        message: String::from_utf8(bytes).unwrap(),
                        span: d.path_span,
                    });
                }
                tree.a = bytes;
                &tree.a[..]
            }
            1 => {
                tree.push(d.inline_expr.as_ref().unwrap());
                &tree.a[..]
            }
            2 => d.loaded.as_ref().unwrap().text.as_bytes(),
            _ => unreachable!(),
        };
        let (status, bytes) = ask(k::ct_data_eval, &q.p, input, &q.names, &display, &q.bytes);
        if status != 0 {
            let id = [
                "",
                "data-type-mismatch",
                "data-enum-value",
                "data-nested-option",
                "data-unsupported-type",
                "data-list-maximum",
                "data-unknown-field",
                "data-missing-field",
                "data-enum-variant",
                "data-refinement-violated",
                "data-const-expr",
                "data-duplicate-key",
                "data-too-large",
                "data-invalid-value",
            ][status as usize];
            let site = u32::from_le_bytes(bytes[..4].try_into().unwrap());
            let span = if site == u32::MAX {
                d.span
            } else {
                tree.sites.iter().find(|(i, _)| *i == site).unwrap().1
            };
            return Err(TypeError {
                id,
                message: String::from_utf8(bytes[4..].to_vec()).unwrap(),
                span,
            });
        }
        shapes
            .static_data
            .insert(d.name.clone(), (ty, bytes.into()));
    }
    Ok(())
}
