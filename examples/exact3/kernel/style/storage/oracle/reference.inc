use exact_kernel_style::{RowValue, StyleValue};

// Use the emitted schema only on the oracle side. No table is constructed
// from it in the K build. Record the stock match groups in declaration order.
fn fields() {
    let source = include_str!(concat!(env!("OUT_DIR"), "/schema.rs"));
    let groups = source
        .split_once("pub fn set_dynamic(")
        .unwrap()
        .1
        .split_once("self.relative.put(")
        .unwrap()
        .0;
    let mut assignment = std::collections::BTreeMap::new();
    for (index, line) in groups
        .lines()
        .filter(|s| s.starts_with("            StyleId::"))
        .enumerate()
    {
        for name in line.trim().split_once(" => ").unwrap().0.split(" | ") {
            assert!(assignment.insert(name, index + 2).is_none());
        }
    }
    let style = StyleProps::default();
    let mut rows = Vec::new();
    for id in StyleId::ALL {
        let v = style.get(id);
        use RowValue::*;
        let tag = match v {
            LineHeight(_) => 0,
            ClipPath(_) => 1,
            ShapeOutside(_) => 2,
            AspectRatio(_) => 3,
            PositionTryFallbacks(_) => 4,
            DragTimeline(_) => 5,
            AnimationTimeline(_) => 6,
            AnimationRange(_) => 7,
            TimelineScope(_) => 8,
            TimelineName(_) => 9,
            ViewTimelineInset(_) => 10,
            Paint(_) => 11,
            DashArray(_) => 12,
            Transform(_) => 13,
            TransformOrigin(_) => 14,
            PaintOrder(_) => 15,
            Marker(_) => 16,
            Filter(_) => 17,
            BackgroundImage(_) => 18,
            BoxShadow(_) => 19,
            BackdropFilter(_) => 20,
            TextShadow(_) => 21,
            FontVariations(_) => 22,
            FontFeatures(_) => 23,
            MaskImage(_) => 24,
            CornerShape(_) => 25,
            RotateAxis(_) => 26,
            SymbolPalette(_) => 27,
            Dimension(_) => 28,
            Number(_) => 29,
            ColorValue(_) => 30,
            Vec2(_) => 31,
            Enum(_) => 32,
            Tracks(_) => 33,
            Placement(_) => 34,
            Transitions(_) => 35,
            Animations(_) => 36,
        };
        let present = match id {
            StyleId::BackgroundColor => style.background_color.is_some(),
            StyleId::TintColor => style.tint_color.is_some(),
            _ => false,
        };
        rows.push(u8::from(present));
        rows.push(tag);
        rows.push(assignment[format!("StyleId::{id:?}").as_str()] as u8);
    }
    emit("fields", &rows);

    // Probe the authored and committed state, including refusals.
    for id in StyleId::ALL {
        let mut s = StyleProps::default();
        s.written = StyleMask::ALL;
        let mut result = Vec::new();
        for input in [
            StyleValue::Auto,
            StyleValue::Number(1.),
            StyleValue::Text("none".into()),
        ] {
            let before = s.clone();
            let write = s.set_dynamic(id, &input);
            if write.is_err() {
                assert_eq!(before, s);
            }
            result.extend(format!("{id:?} {write:?} {:?}\n", s.get(id)).bytes());
            words(&mut result, s.mask);
            words(&mut result, s.written);
        }
        emit("dynamic", &result);
    }
    let mut numbers = Vec::new();
    for n in [
        0u32, 1, 0x7fffffff, 0x80000000, 0xffffffff, 0xc0c00000, 0x7f800000, 0xff800000, 0x7f800001, 0xffc12345,
    ] {
        let mut s = StyleProps::default();
        s.order = n as i32;
        s.z_index = Some(n as i32);
        s.font_weight = n as u16;
        s.opacity = f32::from_bits(n);
        for (id, raw) in [
            (StyleId::Order, n),
            (StyleId::ZIndex, n),
            (StyleId::FontWeight, n & 65535),
            (StyleId::Opacity, n),
        ] {
            if let RowValue::Number(value) = s.get(id) {
                numbers.push(id.bit() as u8);
                numbers.extend(raw.to_le_bytes());
                let canonical = if value.is_nan() { f64::NAN } else { value };
                numbers.extend(canonical.to_bits().to_le_bytes());
            } else {
                panic!()
            }
        }
    }
    emit("numbers", &numbers);
}
