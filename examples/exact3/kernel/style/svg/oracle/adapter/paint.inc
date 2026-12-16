use super::{Paint, PaintFallback};
use crate::style::{Color, ColorValue};
pub(super) fn project(p: &Paint) -> (u32, &str, Option<ColorValue>) {
    match p {
        Paint::None => (1, "", None),
        Paint::CurrentColor => (2, "", None),
        Paint::Color(c) => (3, "", Some(*c)),
        Paint::Url(id, f) => match f {
            PaintFallback::Default => (4, id, None),
            PaintFallback::None => (5, id, None),
            PaintFallback::CurrentColor => (6, id, None),
            PaintFallback::Color(c) => (7, id, Some(*c)),
        },
    }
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
    let receiver = match laser_style::ks_paint_resolve(tag).unwrap() {
        0 => return None,
        1 => current,
        2 => c.unwrap(),
        _ => unreachable!(),
    };
    Some(receiver.resolve(dark))
}
