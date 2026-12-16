use super::{
    length::{project, Viewport},
    path::{Path, Seg},
};
use crate::{Dimension, NodeType, PropId, PropList, StyleProps};
use laser_style as k;

fn radius(mut d: Dimension, vp: Viewport, basis: f32) -> u64 {
    let mut stage = 0;
    let mut value = Some(0f32);
    loop {
        let reply = k::ks_svg_shape_radius(
            stage,
            project(Some(&d)).tag,
            value.is_some(),
            value.unwrap_or_default().to_bits(),
        )
        .unwrap();
        match reply >> 32 {
            0 | 1 => return reply,
            2 => {
                let Dimension::Compare(c) = d else {
                    unreachable!()
                };
                let Some(next) = c.substituted(vp.env) else {
                    return 0;
                };
                d = next;
                stage = 1;
            }
            3 => {
                value = vp.resolve(d.clone(), basis);
                stage = 2;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) fn path(
    node: NodeType,
    props: &PropList,
    style: &StyleProps,
    vp: Viewport,
) -> Option<Path> {
    let mut values = [0; 6];
    let mut text = "";
    for (slot, word) in values.iter_mut().enumerate() {
        let next = k::ks_svg_shape_input(node as u32, slot as u32).unwrap();
        if next == 0 {
            break;
        }
        let field = next as u32;
        let mode = next >> 32;
        if mode >= 5 {
            let input = props.str(PropId::from_wire(field as u16).unwrap());
            if mode == 5 {
                text = input?;
            } else {
                let basis = match mode {
                    6 => vp.width,
                    7 => vp.height,
                    _ => unreachable!(),
                };
                *word = super::length::prop(input, basis).to_bits() as u64;
            }
            continue;
        }
        let d = match field {
            1 => &style.cx,
            2 => &style.cy,
            3 => &style.r,
            4 => &style.rx,
            5 => &style.ry,
            6 => &style.x,
            7 => &style.y,
            8 => &style.width,
            9 => &style.height,
            _ => unreachable!(),
        }
        .clone();
        *word = match mode {
            0 => vp.x(d).to_bits() as u64,
            1 => vp.y(d).to_bits() as u64,
            2 => vp.d(d).to_bits() as u64,
            3 => radius(d, vp, vp.width),
            4 => radius(d, vp, vp.height),
            _ => unreachable!(),
        }
    }
    let mut rows = vec![0; 112];
    let mut scratch = vec![0; 144];
    loop {
        let n = k::ks_svg_shape_geometry(
            node as u32,
            text.as_bytes(),
            &values,
            &mut scratch,
            &mut rows,
        )
        .unwrap();
        if n != u32::MAX {
            return (n != 0).then(|| super::bridge::segments(&rows[..n as usize * 7]));
        }
        super::bridge::grow(&mut rows);
        super::bridge::grow(&mut scratch);
    }
}

pub(super) fn scale(path: &Path, props: &PropList) -> f32 {
    let authored = props
        .get(PropId::PathLength)
        .and_then(|v| v.as_float())
        .unwrap_or_default();
    let mut rows = Vec::with_capacity(path.0.len() * 7);
    for seg in &path.0 {
        let (kind, p) = match *seg {
            Seg::Move(x, y) => (1, [0., 0., 0., 0., x, y]),
            Seg::Line(x, y) => (2, [0., 0., 0., 0., x, y]),
            Seg::Cubic(a, b, c, d, x, y) => (3, [a, b, c, d, x, y]),
            Seg::Close => (4, [0.; 6]),
        };
        rows.push(kind);
        rows.extend(p.map(f32::to_bits));
    }
    k::ks_svg_shape_dash_scale(&rows, authored).unwrap()
}
