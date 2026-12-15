    let width = rect.w.max(1) as usize;
    let mut stops = vec![0; 3 * (display.len() + 1)];
    let mut draw = vec![0; 4 + 6 * display.len()];
    let count = crate::k::term_paint_layout(
        display.as_bytes(), width as u32, multiline, secure, showing_placeholder,
        focused, ctx.caret.try_into().unwrap_or(u32::MAX),
        &[rect.x, rect.y, rect.w, rect.h, clip.x, clip.y, clip.w, clip.h],
        &mut vec![0; display.len()], &mut stops, &mut draw,
    ).unwrap();
    assert_ne!(count, u32::MAX);
    for op in draw[4..draw[3] as usize].chunks_exact(6) {
        let glyph = match op[5] {
            0 => &display[op[2] as usize..op[3] as usize],
            1 => "•",
            3 => " ",
            _ => unreachable!(),
        };
        out.grid.put(op[0], op[1], glyph, op[4] as usize, style, clip);
    }
    out.fields.push(FieldHits { node: node_id, width, stops, count: count as usize });
    if draw[0] != 0 {
        out.grid.cursor = Some((draw[1] as usize, draw[2] as usize));
    }
