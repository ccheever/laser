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
fn visit(colors: impl IntoIterator<Item = Option<ColorValue>>, m: &mut WideMark) {
    let rows = colors.into_iter().map(project).collect::<Vec<_>>();
    m.visit(&rows);
}
impl Colors for Paint {
    fn colors(&self, m: &mut WideMark) {
        let color = match self {
            Paint::Color(c) | Paint::Url(_, PaintFallback::Color(c)) => Some(*c),
            _ => None,
        };
        m.visit(&[project(color)])
    }
}
impl Colors for BoxShadows {
    fn colors(&self, m: &mut WideMark) {
        visit(self.0.iter().map(|s| Some(s.color)), m)
    }
}
impl Colors for TextShadow {
    fn colors(&self, m: &mut WideMark) {
        m.visit(&[project(self.shadow().and_then(|s| s.color))])
    }
}
impl Colors for Gradient {
    fn colors(&self, m: &mut WideMark) {
        visit(self.stops.iter().map(|s| Some(s.color)), m)
    }
}
impl Colors for BackgroundImage {
    fn colors(&self, m: &mut WideMark) {
        self.layers().colors(m)
    }
}
impl Colors for FilterList {
    fn colors(&self, m: &mut WideMark) {
        visit(
            self.0.iter().map(|f| match f {
                FilterFn::DropShadow(.., c) => *c,
                _ => None,
            }),
            m,
        )
    }
}
impl Colors for SymbolPalette {
    fn colors(&self, m: &mut WideMark) {
        self.0.colors(m)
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
