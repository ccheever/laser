pub fn row_json(row: StyleId, v: RowValue<'_>, out: &mut String) {
    use crate::LineHeight;
    let value;
    let (tag, a, text) = match v {
        RowValue::Dimension(Dimension::Compare(c)) => {
            let mut s = String::new();
            c.css(&mut s);
            value = s;
            (24, [0; 4], value.as_str())
        }
        RowValue::Dimension(d) => dim(&d),
        RowValue::LineHeight(LineHeight::Normal) => (29, [0; 4], ""),
        RowValue::LineHeight(LineHeight::Number(n)) => (30, [f(n), 0, 0, 0], ""),
        RowValue::LineHeight(LineHeight::Length(n)) => (31, [f(n), 0, 0, 0], ""),
        RowValue::Number(n) => (32, [n.to_bits(), 0, 0, 0], ""),
        RowValue::Vec2(p) => (33, [f(p.x), f(p.y), 0, 0], ""),
        RowValue::ColorValue(ColorValue::Fixed(c)) => (34, [c.0 as u64, 0, 0, 0], ""),
        RowValue::ColorValue(ColorValue::LightDark(c, d)) => {
            (35, [c.0 as u64, d.0 as u64, 0, 0], "")
        }
        RowValue::Enum(s) => (36, [0; 4], s),
        RowValue::Transitions(_) => (37, [0; 4], ""),
        RowValue::Tracks(_) | RowValue::Placement(_) => (38, [0; 4], ""),
        rest => {
            value = match rest {
                RowValue::ColorValue(ColorValue::Role(i)) => crate::style::roles::role_of(i)
                    .map_or("transparent", |r| r.name)
                    .to_string(),
                RowValue::ColorValue(ColorValue::Platform(i)) => crate::style::roles::platform(i)
                    .map_or_else(|| "transparent".into(), |p| p.text.to_string()),
                RowValue::ColorValue(ColorValue::Wide(i)) => crate::style::wide::wide(i)
                    .map_or_else(|| "transparent".into(), |p| p.text.to_string()),
                RowValue::ColorValue(c) => {
                    let mut s = String::new();
                    crate::gradient::color_css(&mut s, c);
                    s
                }
                RowValue::ClipPath(p) => p.css().to_string(),
                RowValue::AspectRatio(r) => r.css().to_string(),
                RowValue::DragTimeline(d) => d.css().to_string(),
                RowValue::AnimationTimeline(t) => t.css().to_string(),
                RowValue::AnimationRange(r) => r.css().to_string(),
                RowValue::TimelineScope(s) => s.css().to_string(),
                RowValue::TimelineName(n) => n.css().to_string(),
                RowValue::ViewTimelineInset(i) => i.css().to_string(),
                RowValue::PositionTryFallbacks(s) => s.css().to_string(),
                RowValue::BackgroundImage(g) | RowValue::MaskImage(g) => g.css().to_string(),
                RowValue::TextShadow(s) => s.css().to_string(),
                RowValue::FontVariations(v) => v.css().to_string(),
                RowValue::FontFeatures(f) => f.css().to_string(),
                RowValue::BoxShadow(s) => s.css().to_string(),
                RowValue::CornerShape(c) => c.css().to_string(),
                RowValue::RotateAxis(a) => a.css().to_string(),
                RowValue::SymbolPalette(p) => p.css().to_string(),
                RowValue::ShapeOutside(p) => p.css().to_string(),
                RowValue::Paint(p) => p.css().to_string(),
                RowValue::DashArray(d) => d.css().to_string(),
                RowValue::Transform(t) => t.css().to_string(),
                RowValue::TransformOrigin(t) => t.css().to_string(),
                RowValue::PaintOrder(p) => p.css().to_string(),
                RowValue::Marker(m) => m.css().to_string(),
                RowValue::Filter(f) => f.css().to_string(),
                RowValue::BackdropFilter(f) => f.css().to_string(),
                RowValue::Animations(a) => a.css().to_string(),
                _ => unreachable!(),
            };
            (36, [0; 4], value.as_str())
        }
    };
    let mut buf = vec![0; 80];
    loop {
        let n =
            laser_style::ks_wire_json(row.bit(), tag, a[0], a[1], a[2], text.as_bytes(), &mut buf)
                .unwrap() as usize;
        if n <= buf.len() {
            out.push_str(std::str::from_utf8(&buf[..n]).unwrap());
            return;
        }
        buf.resize(n, 0)
    }
}
