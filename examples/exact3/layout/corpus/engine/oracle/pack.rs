fn lc_pack(
    emitted: &[Emitted],
    inline: &[bool],
    text: &[Option<Vec<[i32; 4]>>],
    glyphless: &[bool],
) -> (Vec<i32>, Vec<i32>, Vec<i32>) {
    let mut e = Vec::new();
    for r in emitted {
        e.extend([u32::try_from(r.index).unwrap() as i32, r.piece as i32]);
        e.extend(r.origin);
        e.extend(r.size);
        e.extend(r.border);
        e.extend(r.padding);
        e.extend(r.overflow);
        e.push(r.content.is_some() as i32);
        e.extend(r.content.unwrap_or_default());
        e.extend([
            r.leftward as i32,
            r.upward as i32,
            r.scroll.is_some() as i32,
        ]);
        if let Some(s) = r.scroll {
            e.extend([s.overflow.width.raw(), s.overflow.height.raw()]);
            e.extend(rect_of(s.port));
        } else {
            e.extend([0; 6]);
        }
    }
    let mut m = Vec::new();
    let mut t = Vec::new();
    for (i, &inl) in inline.iter().enumerate() {
        m.extend([
            inl as i32,
            glyphless[i] as i32,
            t.len() as i32,
            text[i].as_ref().map_or(-1, |v| v.len() as i32),
        ]);
        if let Some(v) = &text[i] {
            t.extend(v.iter().flatten().copied());
        }
    }
    (e, m, t)
}
