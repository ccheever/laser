use super::filter::{FilterFn as F, FilterList};
use crate::gradient::ColorText;
use laser_style as k;

pub(super) fn text(filters: &FilterList, mode: ColorText) -> String {
    let mut rows = Vec::with_capacity(filters.0.len() * 6);
    let mut strings = String::new();
    for f in &filters.0 {
        let start = strings.len() as u32;
        let (kind, a, b, c) = match *f {
            F::Url(ref id) => {
                strings.push_str(id);
                (1, 0., 0., 0.)
            }
            F::Blur(x) => (2, x, 0., 0.),
            F::Brightness(x) => (3, x, 0., 0.),
            F::Contrast(x) => (4, x, 0., 0.),
            F::DropShadow(x, y, r, c) => {
                if let Some(color) = c {
                    strings.push_str(&super::session::text(color, mode));
                }
                (5, x, y, r)
            }
            F::Grayscale(x) => (6, x, 0., 0.),
            F::HueRotate(x) => (7, x, 0., 0.),
            F::Invert(x) => (8, x, 0., 0.),
            F::Opacity(x) => (9, x, 0., 0.),
            F::Saturate(x) => (10, x, 0., 0.),
            F::Sepia(x) => (11, x, 0., 0.),
        };
        rows.extend([
            kind,
            a.to_bits(),
            b.to_bits(),
            c.to_bits(),
            start,
            strings.len() as u32,
        ]);
    }
    super::bridge::render(|dst| {
        match mode {
            ColorText::Css => k::ks_filter_list_css(&rows, strings.as_bytes(), dst),
            ColorText::Wire => k::ks_filter_list_wire(&rows, strings.as_bytes(), dst),
        }
        .unwrap()
    })
}
