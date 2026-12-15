use crate::Shapes;
use contract_syntax::File;
use ct_ffi::shadows::ffi as k;
#[path = "shadow_wire.rs"]
mod wire;

pub(crate) fn declare(file: &File, shapes: &mut Shapes) {
    let rows = wire::entries(shapes, Some(file));
    let (text, words) = wire::pack(&rows);
    let mut order = vec![0; rows.len()];
    let n = k::ct_shadows_declare(
        &text,
        &words,
        u32::try_from(shapes.shadows.len()).unwrap(),
        &mut order,
    )
    .unwrap();
    assert_eq!(n >> 32, 0);
    shapes.shadows = order[..n as usize]
        .iter()
        .map(|&i| {
            let (c, name, kind, at) = rows[i as usize];
            ((c.to_owned(), name.to_owned()), (kind, at))
        })
        .collect();
}
pub(crate) fn note(name: &str, component: Option<&str>, shapes: &Shapes) -> String {
    let (data, rows) = wire::pack(&wire::entries(shapes, None));
    let mut dst = vec![0; 192 + 3 * name.len() + 2 * data.len()];
    let n = k::ct_shadows_note(
        name.as_bytes(),
        component.unwrap_or("").as_bytes(),
        component.is_some() as u32,
        &data,
        &rows,
        &mut dst,
    )
    .unwrap();
    assert_eq!(n >> 32, 0);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
