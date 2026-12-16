// Typed projection from the exact-vector adapter.
use exact_vector::record::*;
use crate::ffi;
struct Tape<'a>(std::slice::Iter<'a, u32>);
impl Tape<'_> {
    fn word(&mut self) -> u32 {
        *self.0.next().unwrap()
    }
    fn f(&mut self) -> f32 {
        f32::from_bits(self.word())
    }
    fn paint(&mut self) -> Paint {
        let (tag, light, dark) = (self.word(), self.word(), self.word());
        match tag {
            0 => Paint::None,
            1 => Paint::Current,
            2 | 3 => Paint::Color { light, dark },
            4 => Paint::Row(u16::try_from(light).unwrap()),
            _ => unreachable!(),
        }
    }
    fn segments(&mut self) -> Vec<Seg> {
        (0..self.word())
            .map(|_| match self.word() {
                0 => Seg::Move(self.f(), self.f()),
                1 => Seg::Line(self.f(), self.f()),
                2 => Seg::Cubic(self.f(), self.f(), self.f(), self.f(), self.f(), self.f()),
                3 => Seg::Close,
                _ => unreachable!(),
            })
            .collect()
    }
    fn node(&mut self) -> Node {
        let p = self.word();
        let parent = (p != 65535).then_some(u16::try_from(p).unwrap());
        let k = self.word();
        let transform = (self.word() != 0).then(|| std::array::from_fn(|_| self.f()));
        let opacity = self.f();
        let shape = (k != 0).then(|| {
            let fill = self.paint();
            let fill_opacity = self.f();
            let even_odd = self.word() != 0;
            let stroke = self.paint();
            let width = self.f();
            let cap = [Cap::Butt, Cap::Round, Cap::Square][self.word() as usize];
            let join = [Join::Miter, Join::Round, Join::Bevel][self.word() as usize];
            let miter = self.f();
            let dashes = (0..self.word()).map(|_| self.f()).collect();
            let dash_offset = self.f();
            let stroke_opacity = self.f();
            let geometry = match k {
                1 => Geometry::Path(self.segments()),
                2 => Geometry::Ellipse {
                    cx: self.f(),
                    cy: self.f(),
                    rx: self.f(),
                    ry: self.f(),
                },
                3 => Geometry::Rect {
                    x: self.f(),
                    y: self.f(),
                    w: self.f(),
                    h: self.f(),
                    rx: self.f(),
                    ry: self.f(),
                },
                _ => unreachable!(),
            };
            Shape {
                geometry,
                fill,
                fill_opacity,
                even_odd,
                stroke,
                stroke_opacity,
                width,
                cap,
                join,
                miter,
                dashes,
                dash_offset,
            }
        });
        Node {
            parent,
            transform,
            opacity,
            shape,
        }
    }
    fn record(&mut self) -> Record {
        let flags = self.word();
        let align = match self.word() {
            0 => Align::None,
            n => Align::Fit(((n - 1) % 3) as u8, ((n - 1) / 3) as u8),
        };
        let (nn, nr) = (self.word(), self.word());
        let view_box = (flags & 1 != 0).then(|| std::array::from_fn(|_| self.f()));
        let label = (flags & 4 != 0).then(|| {
            String::from_utf8((0..self.word()).map(|_| self.word() as u8).collect()).unwrap()
        });
        let nodes = (0..nn).map(|_| self.node()).collect();
        let rows = (0..nr)
            .map(|_| Row {
                site: self.word(),
                what: [Dynamic::Fill, Dynamic::Stroke, Dynamic::Color][self.word() as usize],
            })
            .collect();
        assert_eq!(self.0.len(), 0);
        Record {
            view_box,
            align,
            slice: flags & 2 != 0,
            label,
            nodes,
            rows,
        }
    }
}
const ERRORS: &[&str] = &[
    "",
    "stroke-dasharray entry must be finite and non-negative",
    "stroke-dasharray period must be finite",
    "stroke-dasharray period is below minimum 0.25 user units",
    "stroke-dasharray exceeds maximum 1,000 computed dashes",
    "vector wire exceeds 64 KiB budget",
    "truncated",
    "non-finite float",
    "coordinate out of [-1e5, 1e5] range",
    "unknown alignment",
    "node count exceeds 256 limit",
    "invalid utf8 label",
    "paint row index out of range",
    "unknown paint tag",
    "parent must precede child",
    "parent must be a group",
    "group nesting exceeds depth 8",
    "stroke width exceeds 64 limit",
    "miter limit out of [1, 10]",
    "total segments exceed 2,048 limit",
    "unknown path verb",
    "unknown node kind",
    "trailing bytes",
];
