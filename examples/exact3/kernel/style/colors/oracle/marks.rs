use laser_style as k;
fn schema() -> (StyleMask, [u32; StyleId::ALL.len()], usize) {
    let mut mask = StyleMask::EMPTY;
    let mut ids = [0; StyleId::ALL.len()];
    let codecs = StyleId::ALL.map(|id| id.codec() as u32);
    let n = k::ks_visit_schema(&codecs, &mut mask.words, &mut ids).unwrap();
    (mask, ids, n as usize)
}
pub fn coloured() -> StyleMask {
    schema().0
}
impl Colors for StyleProps {
    fn colors(&self, m: &mut WideMark) {
        let (_, ids, n) = schema();
        for &i in &ids[..n] {
            self.get(StyleId::ALL[i as usize]).colors(m);
        }
    }
}
fn project(c: Option<ColorValue>) -> k::KsPackedColor {
    let (tag, bits) = c.map_or((7, 0), packed);
    k::KsPackedColor { tag, bits }
}
// Visits are set unions. Bounded loans preserve every occurrence
// without narrowing a host collection length or reserving its full size.
const VISIT_ROWS: usize = 4096;
#[derive(Default)]
pub(super) struct Projection {
    pub item: k::KsVisit,
    pub colors: Vec<k::KsPackedColor>,
    pub boxes: Vec<k::KsBoxShadow>,
    pub glyphs: Vec<k::KsGlyphShadow>,
    pub filters: Vec<k::KsFilterFn>,
    pub layers: Vec<k::KsGradient>,
    pub ranges: Vec<k::KsSpan>,
    pub stops: Vec<k::KsStop>,
}
impl Projection {
    fn row(tag: u32) -> Self {
        let mut p = Self::default();
        p.item.row.tag = tag;
        p
    }
    fn color(&mut self, c: Option<ColorValue>) -> u32 {
        if c.is_none() {
            return u32::MAX;
        }
        let at = u32::try_from(self.colors.len()).unwrap();
        self.colors.push(project(c));
        at
    }
    fn image(layers: &[Gradient], m: &mut WideMark) {
        let mut p = Self::row(18);
        for gradient in layers {
            for stops in gradient.stops.chunks(VISIT_ROWS) {
                if p.stops.len() + stops.len() > VISIT_ROWS {
                    m.visit(&p);
                    p = Self::row(18);
                }
                p.layers.push(k::KsGradient {
                    stops: u32::try_from(p.ranges.len()).unwrap(),
                    ..Default::default()
                });
                p.ranges.push(k::KsSpan {
                    first: u32::try_from(p.stops.len()).unwrap(),
                    count: u32::try_from(stops.len()).unwrap(),
                });
                p.item.image.count += 1;
                for stop in stops {
                    let color = p.color(Some(stop.color));
                    p.stops.push(k::KsStop { color, ..Default::default() });
                }
            }
        }
        m.visit(&p)
    }
}
impl Colors for Paint {
    fn colors(&self, m: &mut WideMark) {
        let mut p = Projection::row(11);
        p.item.paint.tag = match self {
            Paint::None => 0,
            Paint::CurrentColor => 1,
            Paint::Color(c) => {
                p.item.paint.color = p.color(Some(*c));
                2
            }
            Paint::Url(_, f) => {
                p.item.fallback.tag = match f {
                    PaintFallback::Default => 0,
                    PaintFallback::None => 1,
                    PaintFallback::CurrentColor => 2,
                    PaintFallback::Color(c) => {
                        p.item.fallback.color = p.color(Some(*c));
                        3
                    }
                };
                3
            }
        };
        m.visit(&p)
    }
}
impl Colors for BoxShadows {
    fn colors(&self, m: &mut WideMark) {
        for chunk in self.0.chunks(VISIT_ROWS) {
            let mut p = Projection::row(19);
            for s in chunk {
                let color = p.color(Some(s.color));
                p.boxes.push(k::KsBoxShadow {
                    color,
                    ..Default::default()
                })
            }
            p.item.boxes.count = u32::try_from(p.boxes.len()).unwrap();
            m.visit(&p)
        }
    }
}
impl Colors for TextShadow {
    fn colors(&self, m: &mut WideMark) {
        let mut p = Projection::row(21);
        if let Some(s) = self.shadow() {
            let color = p.color(s.color);
            p.glyphs.push(k::KsGlyphShadow {
                color,
                ..Default::default()
            });
        } else {
            p.item.text.glyph = u32::MAX
        }
        m.visit(&p)
    }
}
impl Colors for Gradient {
    fn colors(&self, m: &mut WideMark) {
        Projection::image(std::slice::from_ref(self), m)
    }
}
impl Colors for BackgroundImage {
    fn colors(&self, m: &mut WideMark) {
        Projection::image(self.layers(), m)
    }
}
impl Colors for FilterList {
    fn colors(&self, m: &mut WideMark) {
        for chunk in self.0.chunks(VISIT_ROWS) {
            let mut p = Projection::row(17);
            for f in chunk {
                use FilterFn::*;
                let mut row = k::KsFilterFn::default();
                row.tag = match f {
                    Url(..) => 0,
                    Blur(..) => 1,
                    Brightness(..) => 2,
                    Contrast(..) => 3,
                    DropShadow(.., c) => {
                        row.color = p.color(*c);
                        4
                    }
                    Grayscale(..) => 5,
                    HueRotate(..) => 6,
                    Invert(..) => 7,
                    Opacity(..) => 8,
                    Saturate(..) => 9,
                    Sepia(..) => 10,
                };
                p.filters.push(row);
            }
            p.item.filters.count = u32::try_from(p.filters.len()).unwrap();
            m.visit(&p)
        }
    }
}
impl Colors for SymbolPalette {
    fn colors(&self, m: &mut WideMark) {
        for chunk in self.0.chunks(VISIT_ROWS) {
            let mut p = Projection::row(27);
            for c in chunk {
                p.color(Some(*c));
            }
            p.item.palette.count = u32::try_from(p.colors.len()).unwrap();
            m.visit(&p)
        }
    }
}

pub(super) fn packed(c: ColorValue) -> (u32, u64) {
    match c {
        ColorValue::Fixed(a) => (0, a.0.into()),
        ColorValue::LightDark(a, b) => (1, u64::from(a.0) | (u64::from(b.0) << 32)),
        ColorValue::Role(id) => (2, id.into()),
        ColorValue::Platform(id) => (3, id.into()),
        ColorValue::Wide(id) => (4, id.into()),
        ColorValue::Moving([x, y, z], a) => (
            5,
            x as u16 as u64
                | ((y as u16 as u64) << 16)
                | ((z as u16 as u64) << 32)
                | (u64::from(a) << 48),
        ),
        ColorValue::Profiled(id) => (6, id.into()),
    }
}

impl Settle for ColorValue {
    fn settle(&mut self) {
        use crate::style::Color;
        let c = project(Some(*self));
        let result = match super::table() {
            Ok(t) => k::ks_visit_settle(c, &t.slots).unwrap(),
            Err(_) => k::ks_visit_settle(c, &[]).unwrap(),
        };
        match result.tag {
            0 => *self = ColorValue::Fixed(Color(result.bits as u32)),
            1 => {
                *self = ColorValue::LightDark(
                    Color(result.bits as u32),
                    Color((result.bits >> 32) as u32),
                )
            }
            7 => {
                super::stale(result.bits as u16);
                *self = ColorValue::Fixed(Color::TRANSPARENT)
            }
            _ => {}
        }
    }
}
