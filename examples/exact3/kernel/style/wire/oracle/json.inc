fn f(n: f32) -> u64 {
    n.to_bits() as u64
}

// Project Rust ordinals and payloads. K selects the wire discriminant
// and the JSON spelling.
pub(crate) fn dimension(d: &Dimension) -> (u32, u32, [u64; 4]) {
    use Dimension::*;
    match *d {
        Auto => (0, 0, [0; 4]),
        Intrinsic(i) => (1, i as u32, [0; 4]),
        Points(n) => (2, 0, [f(n), 0, 0, 0]),
        Percent(n) => (3, 0, [f(n), 0, 0, 0]),
        Calc(n, m) => (4, 0, [f(n), f(m), 0, 0]),
        Env(e, n) => (5, e as u32, [f(n), 0, 0, 0]),
        Region(r, e, n) => (6, r as u32, [f(n), r as u64, e as u64, 0]),
        Segment(v, x, y, n) => (7, v as u32, [f(n), x as u64, y as u64, 0]),
        Viewport(u, n) => (8, u as u32, [f(n), 0, 0, 0]),
        Compare(_) => (9, 0, [0; 4]),
    }
}
/// Append one JSON value.
pub fn row_json(row: StyleId, v: RowValue<'_>, out: &mut String) {
    use crate::LineHeight;
    let mut text = String::new();
    let mut found = true;
    let mut lanes = [0; 4];
    let mut sub = 0;
    let mut kind = 0;
    let tag = match v {
        RowValue::LineHeight(h) => {
            (sub, lanes[0]) = match h {
                LineHeight::Normal => (0, 0),
                LineHeight::Number(n) => (1, f(n)),
                LineHeight::Length(n) => (2, f(n)),
            };
            0
        }
        RowValue::Dimension(d) => {
            (sub, kind, lanes) = dimension(&d);
            if let Dimension::Compare(c) = d {
                c.css(&mut text);
            }
            28
        }
        RowValue::Number(n) => {
            lanes[0] = n.to_bits();
            29
        }
        RowValue::ColorValue(color) => {
            sub = match color {
                ColorValue::Fixed(c) => {
                    lanes[0] = c.0 as u64;
                    0
                }
                ColorValue::LightDark(l, d) => {
                    lanes[0] = l.0 as u64;
                    lanes[1] = d.0 as u64;
                    1
                }
                ColorValue::Role(i) => {
                    lanes[0] = i as u64;
                    2
                }
                ColorValue::Platform(i) => {
                    if let Some(p) = crate::style::roles::platform(i) {
                        text.push_str(&p.text)
                    } else {
                        found = false
                    }
                    lanes[0] = i as u64;
                    3
                }
                ColorValue::Wide(i) => {
                    if let Some(w) = crate::style::wide::wide(i) {
                        text.push_str(&w.text)
                    } else {
                        found = false
                    }
                    lanes[0] = i as u64;
                    4
                }
                ColorValue::Moving(c, a) => {
                    for i in 0..3 {
                        lanes[i] = c[i] as u16 as u64;
                    }
                    kind = a as u32;
                    5
                }
                ColorValue::Profiled(i) => {
                    if let Some(p) = crate::style::profiled::profiled(i) {
                        text.push_str(&p.text)
                    } else {
                        found = false
                    }
                    lanes[0] = i as u64;
                    6
                }
            };
            30
        }
        RowValue::Vec2(p) => {
            lanes[0] = f(p.x);
            lanes[1] = f(p.y);
            31
        }
        RowValue::Enum(s) => {
            text.push_str(s);
            32
        }
        RowValue::Tracks(_) => 33,
        RowValue::Placement(_) => 34,
        RowValue::Transitions(_) => 35,
        RowValue::ClipPath(p) => {
            text = p.css().to_string();
            1
        }
        RowValue::AspectRatio(r) => {
            text = r.css().to_string();
            3
        }
        RowValue::DragTimeline(d) => {
            text = d.css().to_string();
            5
        }
        RowValue::AnimationTimeline(t) => {
            text = t.css().to_string();
            6
        }
        RowValue::AnimationRange(r) => {
            text = r.css().to_string();
            7
        }
        RowValue::TimelineScope(s) => {
            text = s.css().to_string();
            8
        }
        RowValue::TimelineName(n) => {
            text = n.css().to_string();
            9
        }
        RowValue::ViewTimelineInset(i) => {
            text = i.css().to_string();
            10
        }
        RowValue::PositionTryFallbacks(s) => {
            text = s.css().to_string();
            4
        }
        RowValue::BackgroundImage(g) => {
            text = g.css().to_string();
            18
        }
        RowValue::MaskImage(g) => {
            text = g.css().to_string();
            24
        }
        RowValue::TextShadow(s) => {
            text = s.css().to_string();
            21
        }
        RowValue::FontVariations(v) => {
            text = v.css().to_string();
            22
        }
        RowValue::FontFeatures(f) => {
            text = f.css().to_string();
            23
        }
        RowValue::BoxShadow(s) => {
            text = s.css().to_string();
            19
        }
        RowValue::CornerShape(c) => {
            text = c.css().to_string();
            25
        }
        RowValue::RotateAxis(a) => {
            text = a.css().to_string();
            26
        }
        RowValue::SymbolPalette(p) => {
            text = p.css().to_string();
            27
        }
        RowValue::ShapeOutside(p) => {
            text = p.css().to_string();
            2
        }
        RowValue::Paint(p) => {
            text = p.css().to_string();
            11
        }
        RowValue::DashArray(d) => {
            text = d.css().to_string();
            12
        }
        RowValue::Transform(t) => {
            text = t.css().to_string();
            13
        }
        RowValue::TransformOrigin(t) => {
            text = t.css().to_string();
            14
        }
        RowValue::PaintOrder(p) => {
            text = p.css().to_string();
            15
        }
        RowValue::Marker(m) => {
            text = m.css().to_string();
            16
        }
        RowValue::Filter(f) => {
            text = f.css().to_string();
            17
        }
        RowValue::BackdropFilter(f) => {
            text = f.css().to_string();
            20
        }
        RowValue::Animations(a) => {
            text = a.css().to_string();
            36
        }
    };
    let mut buf = vec![0; 80];
    // A chunk can expand sixfold. Keep every borrowed window and
    // output within the u32 slice ABI, even for a very long String.
    let mut start = 0;
    loop {
        let end = text.floor_char_boundary((start + (1 << 20)).min(text.len()));
        let window = tag | (u32::from(start != 0) << 8) | (u32::from(end != text.len()) << 9);
        let n = laser_style::ks_row_json_row_json(
            row.bit(),
            window,
            sub,
            kind,
            lanes[0],
            lanes[1],
            lanes[2],
            found,
            &text.as_bytes()[start..end],
            &mut buf,
        )
        .unwrap() as usize;
        assert!(n > 0);
        if n <= buf.len() {
            out.push_str(std::str::from_utf8(&buf[..n]).unwrap());
            if end == text.len() {
                return;
            }
            start = end;
            continue;
        }
        buf.resize(n, 0)
    }
}
