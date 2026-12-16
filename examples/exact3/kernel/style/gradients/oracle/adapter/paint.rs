use crate::style::roles;
fn packed(c: ColorValue) -> k::KsPackedColor {
    let [tag, a, b, c, d] = authored(c);
    k::ks_color_pack(tag, a, b, c, d).unwrap()
}
fn absent() -> k::KsPackedColor {
    k::KsPackedColor { tag: 7, bits: 0 }
}
fn neutral() -> bool {
    roles::column() == roles::Column::Neutral
}
#[derive(Default)]
struct Paint {
    pool: String,
    rows: Vec<k::KsPaintRow>,
}
impl Paint {
    fn resource(&mut self, c: ColorValue) {
        let v = packed(c);
        let mut row = k::KsPaintRow {
            tag: v.tag,
            id: v.bits as u32,
            value: absent(),
            ..Default::default()
        };
        let text = match c {
            ColorValue::Platform(id) => {
                let Some(p) = roles::platform(id) else { return };
                row.value = packed(p.fallback);
                if let Some(web) = &p.web {
                    row.flags |= 4;
                    row.web = u32::try_from(self.pool.len()).unwrap();
                    row.size = u32::try_from(web.len()).unwrap();
                    self.pool.push_str(web);
                }
                p.text.clone()
            }
            ColorValue::Wide(id) => {
                let Some(w) = crate::style::wide::wide(id) else {
                    return;
                };
                row.value = packed(w.fallback());
                w.text.clone()
            }
            ColorValue::Profiled(id) => {
                let Some(w) = crate::style::profiled::profiled(id) else {
                    return;
                };
                w.text.clone()
            }
            _ => return,
        };
        row.first = u32::try_from(self.pool.len()).unwrap();
        row.count = u32::try_from(text.len()).unwrap();
        self.pool.push_str(&text);
        self.report(c, &mut row);
        self.rows.push(row);
    }
    fn report(&self, c: ColorValue, row: &mut k::KsPaintRow) {
        if let Some(light) = roles::reported(c, false) {
            row.flags |= 1;
            row.light = light.0
        }
        if let Some(dark) = roles::reported(c, true) {
            row.flags |= 2;
            row.dark = dark.0
        }
    }
    fn session(c: ColorValue, accent: Option<ColorValue>) -> Self {
        let mut paint = Self::default();
        if matches!(c, ColorValue::Role(_)) {
            let bindings = roles::overrides();
            for id in 0..=u8::MAX {
                if roles::role_of(id).is_none() {
                    break;
                }
                let mut row = k::KsPaintRow {
                    tag: 2,
                    id: id.into(),
                    value: absent(),
                    ..Default::default()
                };
                if let Some((_, replacement)) = bindings.iter().find(|(i, _)| *i == id) {
                    row.value = packed(*replacement);
                    paint.resource(*replacement);
                }
                paint.report(ColorValue::Role(id), &mut row);
                paint.rows.push(row);
            }
            if let Some(v) = accent {
                paint.resource(v)
            }
        } else {
            paint.resource(c)
        }
        paint
    }
}
fn session_pixel(c: ColorValue, dark: bool) -> u32 {
    let accent = roles::scoped_accent();
    let paint = Paint::session(c, accent);
    k::ks_grad_pixel(
        packed(c),
        accent.map(packed).unwrap_or_else(absent),
        &paint.rows,
        dark,
        neutral(),
    )
    .unwrap()
}
