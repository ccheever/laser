    let mut ops = vec![0; (data.len() / CELL_STRIDE) * 6];
    let n = crate::k::term_raster_cells(
        &[rect.x, rect.y, rect.w, rect.h, visible.x, visible.y, visible.w, visible.h],
        frame_cols.try_into().unwrap(), frame_rows.try_into().unwrap(), data, &mut ops,
    ).unwrap();
    let rgb = |v: u32| {
        let [none, r, g, b] = v.to_be_bytes();
        (none == 0).then_some(Rgb(r,g,b))
    };
    let mut buf = [0; 4];
    for op in ops[..n as usize].chunks_exact(6) {
        let text = char::from_u32(op[2] & 0xffffff).unwrap().encode_utf8(&mut buf);
        grid.put(op[0] as i32, op[1] as i32, text, (op[2] >> 24) as usize, Style {
            fg: rgb(op[3]), bg: rgb(op[4]), bold: op[5]&1 != 0, faint: op[5]&2 != 0,
            italic: op[5]&4 != 0, underline: op[5]&8 != 0, reverse: op[5]&16 != 0,
            ..Style::default()
        }, visible);
    }
