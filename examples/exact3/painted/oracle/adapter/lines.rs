use super::{Accessible, Read};
fn field(b: &mut Vec<u8>, value: &[u8]) {
    b.extend(u32::try_from(value.len()).unwrap().to_le_bytes());
    b.extend_from_slice(value)
}
fn word(b: &mut Vec<u8>, n: u32) {
    field(b, &n.to_le_bytes());
}
fn words(b: &mut Vec<u8>, items: &[u32]) {
    b.extend((u32::try_from(std::mem::size_of_val(items)).expect("word extent")).to_le_bytes());
    for n in items {
        b.extend(n.to_le_bytes());
    }
}
fn frame(b: &mut Vec<u8>, (x, y, w, h): (f32, f32, f32, f32)) {
    words(b, &[x.to_bits(), y.to_bits(), w.to_bits(), h.to_bits()]);
}
pub fn access(a: &[Accessible], dst: &mut Vec<u8>) {
    access_with(a, dst, &mut str::to_owned)
}
fn access_with<'a>(
    a: &'a [Accessible],
    dst: &mut Vec<u8>,
    lend: &mut impl FnMut(&'a str) -> String,
) {
    for n in a {
        let mut b = vec![];
        word(&mut b, n.node);
        word(&mut b, n.role as u32);
        field(&mut b, lend(&n.name).as_bytes());
        frame(&mut b, n.frame);
        field(&mut b, &[n.takes_input as u8]);
        field(&mut b, &[n.reachable as u8]);
        if let Some(level) = n.level {
            word(&mut b, level)
        } else {
            field(&mut b, &[])
        }
        dst.extend([0, n.platform_name as u8]);
        field(dst, &b);
        access_with(&n.children, dst, lend);
        dst.push(4);
    }
}
pub fn display(r: &Read, emit: &mut impl FnMut(u32, u32, bool, &[u8])) {
    display_with(r, emit, &mut str::to_owned)
}
fn display_with<'a>(
    r: &'a Read,
    emit: &mut impl FnMut(u32, u32, bool, &[u8]),
    lend: &mut impl FnMut(&'a str) -> String,
) {
    for d in &r.display {
        let mut b = vec![];
        word(&mut b, d.node);
        frame(&mut b, d.rectangle);
        if let Some(p) = &d.paint {
            words(
                &mut b,
                &[
                    p.node,
                    p.background_light,
                    p.background_dark,
                    p.top.to_bits(),
                    p.top_light,
                    p.top_dark,
                    p.right.to_bits(),
                    p.right_light,
                    p.right_dark,
                    p.bottom.to_bits(),
                    p.bottom_light,
                    p.bottom_dark,
                    p.left.to_bits(),
                    p.left_light,
                    p.left_dark,
                    p.top_left_x.to_bits(),
                    p.top_left_y.to_bits(),
                    p.top_right_x.to_bits(),
                    p.top_right_y.to_bits(),
                    p.bottom_right_x.to_bits(),
                    p.bottom_right_y.to_bits(),
                    p.bottom_left_x.to_bits(),
                    p.bottom_left_y.to_bits(),
                ],
            );
        } else {
            field(&mut b, &[])
        }
        if let Some(t) = &d.text {
            let t = lend(t);
            b.extend((u32::try_from(t.len() + 1).expect("tagged text extent")).to_le_bytes());
            b.push(1);
            b.extend(t.as_bytes());
        } else {
            field(&mut b, &[])
        }
        if let Some(f) = &d.font {
            words(&mut b, &[f.node, f.size.to_bits()])
        } else {
            field(&mut b, &[])
        }
        if let Some(c) = &d.colour {
            words(&mut b, &[c.node, c.light, c.dark])
        } else {
            field(&mut b, &[])
        }
        if let Some(v) = &d.drawn_by_role {
            words(&mut b, &[v.role as u32, v.flags])
        } else {
            field(&mut b, &[])
        }
        match d.clip {
            super::Clip::Unspecified => word(&mut b, 0),
            super::Clip::Unclipped => word(&mut b, 1),
            super::Clip::Rectangle(rect) => frame(&mut b, rect),
        }
        emit(1, 0, false, &b);
    }
    let mut ids = vec![];
    for id in &r.covered {
        ids.extend(id.to_le_bytes());
    }
    emit(2, 0, false, &ids);
    ids.clear();
    for (id, owner) in &r.owned {
        ids.extend(id.to_le_bytes());
        ids.extend(owner.to_le_bytes());
    }
    emit(3, 0, false, &ids);
}

pub fn pack(r: &Read, tree: bool) -> Vec<u8> {
    pack_with(r, tree, str::to_owned)
}
pub fn pack_with<'a>(r: &'a Read, tree: bool, mut lend: impl FnMut(&'a str) -> String) -> Vec<u8> {
    let mut dst = vec![];
    if tree {
        access_with(&r.accessibility, &mut dst, &mut lend);
    } else {
        display_with(
            r,
            &mut |kind, _, _, data| {
                dst.extend([kind as u8, 0]);
                field(&mut dst, data);
            },
            &mut lend,
        )
    }
    dst
}
