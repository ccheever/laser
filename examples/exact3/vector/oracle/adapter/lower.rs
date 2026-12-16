use port_vector::ffi;
fn view_box(s: &str) -> Option<svg::ViewBox> {
    let mut values = [0; 4];
    let n = ffi::vector_lengths(s.as_bytes(), false, &mut values).unwrap();
    let [x, y, width, height] = values.map(f32::from_bits);
    (n == 4).then_some(svg::ViewBox {
        x,
        y,
        width,
        height,
    })
}
fn aspect(s: &str) -> Option<(Align, bool)> {
    let n = ffi::vector_aspect(s.as_bytes()).unwrap();
    if n == 255 {
        return None;
    }
    let a = (n & 15) as u8;
    Some((
        if a == 0 {
            Align::None
        } else {
            Align::Fit((a - 1) % 3, (a - 1) / 3)
        },
        n & 16 != 0,
    ))
}
fn length(v: Value) -> Option<f32> {
    let bits = match v {
        Value::Str(s) => ffi::vector_length(s.as_bytes()).unwrap(),
        Value::Num(x) => ffi::vector_numeric_length(x).unwrap(),
        _ => return None,
    };
    (bits != u32::MAX).then(|| f32::from_bits(bits))
}
fn dashes(s: &str) -> Option<Vec<f32>> {
    let mut dst = [0; 255];
    let n = ffi::vector_lengths(s.as_bytes(), true, &mut dst).unwrap();
    (n != 255).then(|| {
        dst[..n as usize]
            .iter()
            .copied()
            .map(f32::from_bits)
            .collect()
    })
}

pub fn template(bounds: &str, paths: &str, even_odd: bool) -> Result<Record, String> {
    let mut size = 128;
    loop {
        let mut dest = vec![0; size];
        let result = ffi::vector_template(
            bounds.as_bytes(),
            paths.as_bytes(),
            even_odd,
            &mut vec![0; size],
            &mut vec![0; size],
            &mut dest,
        )
        .unwrap();
        match result as u32 {
            23 => size = { assert!(size < u32::MAX as usize, "output reaches the 2^32-1 element K slice limit"); (size * 2).min(u32::MAX as usize) },
            0 => return Ok(crate::record::from_tape(&dest[..(result >> 32) as usize])),
            code => {
                let mut error = [0; 96];
                let n = ffi::vector_template_error(code, &mut error).unwrap();
                assert!(n != 0);
                return Err(String::from_utf8(error[..n as usize].to_vec()).unwrap());
            }
        }
    }
}
fn path_data(d: &str) -> (Option<Vec<Seg>>, usize) {
    let mut size = 128;
    loop {
        let mut dest = vec![0; size];
        let result = ffi::vector_path_data(
            d.as_bytes(),
            &mut vec![0; size],
            &mut vec![0; size],
            &mut dest,
        )
        .unwrap();
        match result as u32 {
            23 => size = { assert!(size < u32::MAX as usize, "output reaches the 2^32-1 element K slice limit"); (size * 2).min(u32::MAX as usize) },
            0 => {
                return (
                    Some(crate::record::path_tape(&dest[..(result >> 32) as usize])),
                    dest[0] as usize,
                )
            }
            34 => return (None, dest[0] as usize),
            _ => unreachable!(),
        }
    }
}
fn transform_words(s: &str) -> Option<Option<[f32; 6]>> {
    let mut m = [0; 6];
    let mut rows = vec![0; 128];
    loop {
        match ffi::vector_transform(s.as_bytes(), &mut rows, &mut m).unwrap() {
            0 => return None,
            1 => return Some(None),
            2 => return Some(Some(m.map(f32::from_bits))),
            0xfffffffe => rows.resize({ assert!(rows.len() < u32::MAX as usize, "output reaches the 2^32-1 element K slice limit"); (rows.len() * 2).min(u32::MAX as usize) }, 0),
            _ => unreachable!(),
        }
    }
}
fn shape(
    ty: NodeType,
    text: &BTreeMap<PropId, String>,
    lengths: &BTreeMap<StyleId, f32>,
) -> Option<Geometry> {
    use StyleId::*;
    let len = |id| lengths.get(&id).map(|x| x.to_bits()).unwrap_or(u32::MAX);
    let mut a = [u32::MAX; 6];
    let mut s = "";
    let kind = match ty {
        NodeType::SvgCircle => {
            a[..3].copy_from_slice(&[len(Cx), len(Cy), len(R)]);
            1
        }
        NodeType::SvgEllipse => {
            a = [len(Cx), len(Cy), u32::MAX, u32::MAX, len(Rx), len(Ry)];
            2
        }
        NodeType::SvgRect => {
            a = [len(X), len(Y), len(Width), len(Height), len(Rx), len(Ry)];
            3
        }
        NodeType::SvgLine => {
            for (i, key) in [PropId::X1, PropId::Y1, PropId::X2, PropId::Y2]
                .iter()
                .enumerate()
            {
                if let Some(v) = text.get(key) {
                    a[i] = ffi::vector_length(v.as_bytes()).unwrap()
                }
            }
            4
        }
        NodeType::SvgPolyline | NodeType::SvgPolygon => {
            s = text.get(&PropId::Points)?;
            if ty == NodeType::SvgPolygon {
                6
            } else {
                5
            }
        }
        _ => return None,
    };
    let mut size = 128;
    loop {
        let mut v = vec![0; size];
        let n = ffi::vector_lower_shape(
            kind,
            &a,
            s.as_bytes(),
            &mut vec![0; size],
            &mut vec![0; size],
            &mut v,
        )
        .unwrap();
        if n == 0 {
            return None;
        }
        if n == 0xfffffffe {
            size = { assert!(size < u32::MAX as usize, "output reaches the 2^32-1 element K slice limit"); (size * 2).min(u32::MAX as usize) };
            continue;
        }
        let f = |i: usize| f32::from_bits(v[i]);
        return Some(match v[0] {
            1 => Geometry::Path(crate::record::path_tape(&v[1..n as usize])),
            2 => Geometry::Ellipse {
                cx: f(1),
                cy: f(2),
                rx: f(3),
                ry: f(4),
            },
            3 => Geometry::Rect {
                x: f(1),
                y: f(2),
                w: f(3),
                h: f(4),
                rx: f(5),
                ry: f(6),
            },
            _ => unreachable!(),
        });
    }
}
