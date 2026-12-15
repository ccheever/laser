use crate::controls::{C, Extra, Part, effects::Effect};
use exact_layout::FloatSide;
#[derive(Default)]
pub struct Page {
    pub e: Vec<i32>,
    pub p: Vec<i32>,
    pub x: Vec<i32>,
    pub extra: Vec<i32>,
    pub text: Vec<u8>,
}
impl Page {
    fn add(&mut self, item: Extra) {
        let (mut start, mut len) = (0, 0);
        let (kind, a, b) = match item {
            Extra::UnicodeBidiPlaintext => (0, 0, 0),
            Extra::LineHeightUnits(n) => (1, n, 0),
            Extra::Float(s) => (
                2,
                match s {
                    FloatSide::Left => 1,
                    FloatSide::Right => 2,
                    _ => 0,
                },
                0,
            ),
            Extra::Effect(e) => match e {
                Effect::Filter => (3, 0, 0),
                Effect::BackdropFilter => (4, 0, 0),
                Effect::Rotate => (5, 0, 0),
                Effect::Scale => (6, 0, 0),
                Effect::Transform => (7, 0, 0),
                Effect::Translate([x, y]) => (8, x.to_bits() as i32, y.to_bits() as i32),
            },
            Extra::FlexIntrinsic(d, k) => (9, d as i32, k as i32),
            Extra::AutoRatio(w, h) => (10, w.into(), h.into()),
            Extra::FlexFactor(grow, v) => (11, grow as i32, v.to_bits() as i32),
            Extra::Wide(name, n) => {
                start = self.text.len() as i32;
                len = name.len() as i32;
                self.text.extend(name.bytes());
                (12, n, 0)
            }
        };
        self.extra.extend([kind, a, b, start, len])
    }
    pub fn push(&mut self, c: &C) {
        self.e.extend([
            c.span as i32,
            self.p.len() as i32,
            c.properties.len() as i32,
            self.extra.len() as i32,
            c.extra.len() as i32,
        ]);
        for prop in &c.properties {
            self.p.extend(pack(prop, &mut self.x));
        }
        for &item in &c.extra {
            self.add(item)
        }
        for part in &c.parts {
            match part {
                Part::Text(s) => {
                    self.e
                        .extend([2, self.text.len() as i32, s.len() as i32, 0, 0]);
                    self.text.extend(s.bytes());
                }
                Part::Box(child) => self.push(child),
            }
        }
        self.e.extend([3, 0, 0, 0, 0]);
    }
}
