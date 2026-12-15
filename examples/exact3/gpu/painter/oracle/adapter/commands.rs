fn command_words(cmd: &PainterCommand, index: u32) -> (u32, Vec<u32>) {
    let color = |c: Color| u32::from_be_bytes([c.r, c.g, c.b, c.a]);
    let draw = |p: &Path, r: FillRule, extra: u32, ink: &Ink| {
        let mut v = vec![r as u32, extra];
        match ink {
            Ink::Solid(c) => {
                v.push(0);
                v.extend(c.map(f32::to_bits))
            }
            Ink::Shaded(_) => v.extend([1, index, 0, 0, 0]),
            Ink::Floored(c) => {
                v.push(2);
                v.extend(c.map(u32::from))
            }
        }
        v.extend_from_slice(&crate::pack::path_words(p, Transform::identity())[6..]);
        v
    };
    match cmd {
        PainterCommand::Save => (0, vec![]),
        PainterCommand::Restore => (1, vec![]),
        PainterCommand::Draw {
            path,
            rule,
            ink,
            op,
        } => (2, draw(path, *rule, *op as u32, ink)),
        PainterCommand::Clip {
            path,
            rule,
            transform,
        } => {
            let mut v = vec![*rule as u32];
            v.extend(crate::pack::path_words(path, *transform));
            (3, v)
        }
        PainterCommand::Blurred {
            path,
            rule,
            ink,
            sigma,
        } => (4, draw(path, *rule, sigma.to_bits(), ink)),
        PainterCommand::Fill {
            path,
            rule,
            transform,
            color: c,
            alpha,
            op,
        } => {
            let mut v = vec![*op as u32, color(*c), alpha.to_bits()];
            v.extend(transform.0.map(f32::to_bits));
            v.push(*rule as u32);
            v.extend_from_slice(&crate::pack::path_words(path, *transform)[6..]);
            (5, v)
        }
        PainterCommand::Stroke {
            path,
            style,
            transform,
            color: c,
            alpha,
            op,
        } => {
            let mut v = vec![*op as u32, color(*c), alpha.to_bits()];
            v.extend(crate::pack::stroke_words(&[], *style, *transform));
            v.extend_from_slice(&crate::pack::path_words(path, *transform)[6..]);
            (6, v)
        }
        PainterCommand::GlyphRuns {
            origin,
            doc,
            default_color,
        } => {
            let mut v = origin.map(f32::to_bits).to_vec();
            v.push(color(*default_color));
            v.extend(crate::document::words(doc));
            (7, v)
        }
        PainterCommand::BlurRect {
            x,
            y,
            width,
            height,
            sigma,
            tint,
        } => (
            8,
            vec![
                *x,
                *y,
                *width,
                *height,
                sigma.to_bits(),
                tint.is_some() as u32,
                tint.map_or(0, color),
            ],
        ),
    }
}

// The public tuple field remains a Vec for clients that construct it directly.
// Decode the record actually published by K for each convenience method.
pub(crate) fn publish(out: &mut Vec<PainterCommand>, value: PainterCommand) {
    let (tag, payload) = command_words(&value, out.len().try_into().unwrap());
    let mut record = vec![0; 4 + payload.len()];
    assert!(gp_engine::gp_list_init(&mut record).unwrap());
    assert!(gp_engine::gp_append(&mut record, tag, &payload).unwrap());
    let mut cursor = [2, 0];
    assert_eq!(gp_engine::gp_visit(&record, &mut cursor).unwrap(), 0);
    let p = &record[4..cursor[0] as usize];
    let color = |x: u32| {
        let [r, g, b, a] = x.to_be_bytes();
        Color { r, g, b, a }
    };
    out.push(match record[2] {
        0 => PainterCommand::Save,
        1 => PainterCommand::Restore,
        3 => PainterCommand::Clip {
            path: crate::path::unpack_path(&p[7..]),
            rule: [crate::FillRule::NonZero, crate::FillRule::EvenOdd][p[0] as usize],
            transform: Transform(std::array::from_fn(|i| f32::from_bits(p[i + 1]))),
        },
        7 => PainterCommand::GlyphRuns {
            origin: [p[0], p[1]].map(f32::from_bits),
            default_color: color(p[2]),
            doc: crate::document::unpack(&p[3..]),
        },
        8 => PainterCommand::BlurRect {
            x: p[0],
            y: p[1],
            width: p[2],
            height: p[3],
            sigma: f32::from_bits(p[4]),
            tint: (p[5] != 0).then(|| color(p[6])),
        },
        _ => unreachable!(),
    });
}
