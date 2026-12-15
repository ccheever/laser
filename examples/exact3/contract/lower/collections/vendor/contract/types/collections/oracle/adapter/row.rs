#[path = "shape_input.rs"]
mod shape_input;
fn check_row(d: &CollectionDecl, s: &Shapes) -> Result<(), TypeError> {
    let mut p = shape_input::keys(d, s).to_vec();
    let second = d.second_key.as_ref().map_or("", |(n, _)| n.as_str());
    p.push(d.order.len() as u32);
    let extra = format!("{}{}", d.order, second);
    let (tag, message) = ask(
        k::ct_collections_shape,
        &p,
        &d.name,
        &d.shape,
        &d.key,
        &extra,
    );
    let (id, span) = match tag {
        0 => return Ok(()),
        1 => ("type-collection-shape", d.shape_span),
        2 => ("type-collection-width", d.shape_span),
        3 => ("type-collection-key", d.key_span),
        4 => ("lower-collection-key", d.key_span),
        5 => ("lower-collection-key", d.second_key.as_ref().unwrap().1),
        6 => ("type-collection-order-field", d.order_span),
        _ => unreachable!(),
    };
    err(id, message, span)
}
pub(super) fn unheld_fields(file: &File, s: &Shapes) -> Vec<TypeError> {
    let mut errors = Vec::new();
    for d in file.collections() {
        let Some(shape) = file.shapes.iter().find(|r| r.name == d.shape) else {
            continue;
        };
        for field in &shape.fields {
            let Some((_, ty)) = s.field(&d.shape, &field.name) else {
                continue;
            };
            let (p, pool) = shape_input::field(ty, d);
            let (tag, message) = ask(
                k::ct_collections_field,
                &p,
                &field.name,
                &d.shape,
                &ty.to_string(),
                &pool,
            );
            let id = match tag {
                0 => continue,
                1 => "type-collection-field",
                2 => "lower-collection-shape",
                _ => unreachable!(),
            };
            errors.push(TypeError {
                id,
                message,
                span: field.span,
            })
        }
    }
    errors
}
