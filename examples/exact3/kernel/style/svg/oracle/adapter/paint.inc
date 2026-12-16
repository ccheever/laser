use super::{Paint, PaintFallback};
use crate::style::{Color, ColorValue};
pub(super) fn project(p: &Paint) -> (u32, &str, Option<ColorValue>) {
    let mut paint=laser_style::KsPaint::default();
    let mut f=laser_style::KsPaintFallback::default();
    let (tag,id,c):(u32,&str,Option<ColorValue>)=match p {
        Paint::None => (0,"",None),
        Paint::CurrentColor => (1,"",None),
        Paint::Color(c) => (2,"",Some(*c)),
        Paint::Url(id, fallback) => {
            let (kind,c)=match fallback {
                PaintFallback::Default=>(0,None),
                PaintFallback::None=>(1,None),
                PaintFallback::CurrentColor=>(2,None),
                PaintFallback::Color(c)=>(3,Some(*c)),
            };
            f.tag=kind;
            (3,id,c)
        }
    };
    paint.tag=tag;
    (laser_style::ks_svg_paint_snapshot(paint,f).unwrap(),id,c)
}
pub(super) fn fallback(p: &Paint) -> Option<Paint> {
    let (tag, _, c) = project(p);
    match laser_style::ks_paint_fallback(tag).unwrap() {
        0 => None,
        1 => Some(Paint::None),
        2 => Some(Paint::CurrentColor),
        3 => Some(Paint::Color(c.unwrap())),
        _ => unreachable!(),
    }
}
pub(super) fn resolve(p: &Paint, current: ColorValue, dark: bool) -> Option<Color> {
    let (tag, _, c) = project(p);
    let receiver = laser_style::ks_paint_resolve(tag).unwrap();
    super::session::resolve(receiver,current,c,dark)
}
