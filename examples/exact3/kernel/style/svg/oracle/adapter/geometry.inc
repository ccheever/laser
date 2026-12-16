use super::{
    length::{project, Viewport},
    path::{Path, Seg},
};
use crate::{Dimension, NodeType, PropId, PropList, StyleProps};
use laser_style as k;

struct Properties<'a> {
    ids: Vec<u32>, values: Vec<k::KsPropValue>, strings: Vec<&'a str>,
}
impl<'a> Properties<'a> {
    fn new(props: &'a PropList) -> Self {
        use crate::props::PropValue::*;
        let mut p=Self{ids:Vec::new(), values:Vec::new(), strings:Vec::new()};
        for (id,v) in props.iter() {
            let mut item=k::KsPropValue::default();
            item.tag=match v {
                Str(s)=>{item.text=p.strings.len() as u32;p.strings.push(s.as_str());0}
                Bool(v)=>{item.bits=*v as u64;1}
                Int(v)=>{item.bits=*v as u64;2}
                Float(v)=>{item.bits=v.to_bits();3}
            };
            p.ids.push(id as u32);
            p.values.push(item);
        }
        p
    }
    fn list(&self) -> k::KsPropList {k::KsPropList{first:0,count:self.ids.len() as u32}}
    fn position(&self,id:u32) -> u64 {k::ks_pt_position(&self.ids,id).unwrap()}
    fn text(&self,id:u32) -> Option<&'a str> {
        let handle=k::ks_svg_prop_text(self.list(),self.position(id),&self.values).unwrap();
        (handle>>32==1).then(||self.strings[handle as u32 as usize])
    }
}
pub(super) fn view_box(props:&PropList) -> Option<super::ViewBox> {
    super::bridge::view_box(Properties::new(props).text(PropId::ViewBox as u32)?)
}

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
                d = if c.node().is_some() {
                    Dimension::Compare(c)
                } else {
                    let Some(next) = c.substituted(vp.env) else { return 0 };
                    next
                };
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
    use crate::StyleId;
    let props=Properties::new(props);
    let ids=[StyleId::Cx,StyleId::Cy,StyleId::R,StyleId::Rx,StyleId::Ry,StyleId::X,StyleId::Y,StyleId::Width,StyleId::Height].map(|v|v as u32);
    let dimensions=[&style.cx,&style.cy,&style.r,&style.rx,&style.ry,&style.x,&style.y,&style.width,&style.height];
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
            let input = props.text(field);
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
        let ordinary=k::KsRows{first:0,count:dimensions.len() as u32,refs:1};
        let handle=k::ks_svg_style_input(&k::KsStyleProps::default(),&[ordinary],&ids,field).unwrap();
        let d=dimensions[handle as usize-1].clone();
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
    let props=Properties::new(props);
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
    k::ks_svg_path_scale(props.list(),props.position(PropId::PathLength as u32),&props.values,&rows).unwrap()
}
