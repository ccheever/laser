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
