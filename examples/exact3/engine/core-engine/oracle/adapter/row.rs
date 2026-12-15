fn marshal<const BORDERS: bool>(
    node: u32,
    border: BorderPaint,
    style: &ComputedStyle,
    paint: Option<&PaintInputs<'_>>,
    text: bool,
    symbol: bool,
) -> [u32; 44] {
    let mut row = [0; 44];
    row[0] = node;
    row[1] = BORDERS as u32
        | ((cfg!(not(any(target_os = "ios", exact_no_scene_colours))) as u32) << 1)
        | ((text as u32) << 2)
        | ((symbol as u32) << 3)
        | ((style.text.colour() as u32) << 4)
        | ((style.text.role_ink() as u32) << 5);
    row[2] = style.color;
    row[3] = border.roles.into();
    row[4..8].copy_from_slice(&border.widths);
    for i in 0..4 {
        row[8 + 2 * i] = border.colours[i].0;
        row[9 + 2 * i] = border.colours[i].1;
        row[16 + i] = style.border_style[i].into();
    }
    if let Some(p) = paint {
        row[20..22].copy_from_slice(&p.background);
        row[30..35].copy_from_slice(&p.roles.map(u32::from));
        for i in 0..4 {
            row[22 + 2 * i..24 + 2 * i].copy_from_slice(&p.corners[i].map(f32::to_bits));
            if let Some(pair) = p.borders[i] {
                row[35] |= 1 << i;
                row[36 + 2 * i..38 + 2 * i].copy_from_slice(&pair);
            }
        }
    }
    row
}
