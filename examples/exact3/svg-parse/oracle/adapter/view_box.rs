use crate::{k, transform::decode};
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
pub fn parse_view_box(s: &str) -> Option<ViewBox> {
    let k::SvgBox {
        x,
        y,
        width,
        height,
        ok,
    } = k::svg_parse_view_box(s.as_bytes()).unwrap();
    ok.then_some(ViewBox {
        x,
        y,
        width,
        height,
    })
}
pub fn view_box_transform(
    v: Option<ViewBox>,
    preserve: Option<&str>,
    w: f32,
    h: f32,
) -> Option<[f32; 6]> {
    let b = v
        .map(
            |ViewBox {
                 x,
                 y,
                 width,
                 height,
             }| k::SvgBox {
                x,
                y,
                width,
                height,
                ok: true,
            },
        )
        .unwrap_or_default();
    let m = k::svg_view_box_transform(&b, preserve.unwrap_or_default().as_bytes(), w, h).unwrap();
    m.ok.then(|| decode(m))
}
