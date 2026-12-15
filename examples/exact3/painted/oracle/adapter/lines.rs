use super::{Accessible, Read};
fn row(
    kind: u32,
    depth: u32,
    platform: bool,
    fields: &[String],
    emit: &mut impl FnMut(u32, u32, bool, &[u8]),
) {
    let mut buf = vec![];
    for field in fields {
        buf.extend((field.len() as u32).to_le_bytes());
        buf.extend(field.as_bytes());
    }
    emit(kind, depth, platform, &buf)
}
pub fn access(a: &[Accessible], depth: u32, emit: &mut impl FnMut(u32, u32, bool, &[u8])) {
    for n in a {
        row(
            0,
            depth,
            n.platform_name,
            &[
                n.node.to_string(),
                format!("{:?}", n.role),
                format!("{:?}", n.name),
                format!("{:?}", n.frame),
                n.takes_input.to_string(),
                n.reachable.to_string(),
                n.level.map(|x| x.to_string()).unwrap_or_default(),
            ],
            emit,
        );
        access(&n.children, depth + 1, emit);
    }
}
pub fn display(r: &Read, emit: &mut impl FnMut(u32, u32, bool, &[u8])) {
    for d in &r.display {
        row(
            1,
            0,
            false,
            &[
                d.node.to_string(),
                format!("{:?}", d.rectangle),
                format!("{:?}", d.paint),
                format!("{:?}", d.text),
                format!("{:?}", d.font),
                format!("{:?}", d.colour),
                format!("{:?}", d.drawn_by_role),
                format!("{:?}", d.clip),
            ],
            emit,
        );
    }
    if !r.covered.is_empty() {
        row(2, 0, false, &[format!("{:?}", r.covered)], emit)
    }
    if !r.owned.is_empty() {
        row(3, 0, false, &[format!("{:?}", r.owned)], emit)
    }
}
