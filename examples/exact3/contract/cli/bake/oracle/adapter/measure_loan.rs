use exact_layout::LayoutUnit;
pub fn pack(
    known: [Option<LayoutUnit>; 2],
    w: f32,
    h: f32,
    ratio: bool,
    text: Option<([f32; 4], Option<f32>)>,
) -> Vec<u8> {
    let flags = text.is_some() as u32
        | (known[0].is_some() as u32) << 1
        | (known[1].is_some() as u32) << 2
        | (ratio as u32) << 3
        | (text.is_some_and(|t| t.1.is_some()) as u32) << 4;
    let (sizes, base) = text.unwrap_or_default();
    [
        flags,
        known[0].map_or(0, |x| x.raw() as u32),
        known[1].map_or(0, |x| x.raw() as u32),
        w.to_bits(),
        h.to_bits(),
        sizes[0].to_bits(),
        sizes[1].to_bits(),
        sizes[2].to_bits(),
        sizes[3].to_bits(),
        base.unwrap_or_default().to_bits(),
    ]
    .into_iter()
    .flat_map(u32::to_le_bytes)
    .collect()
}
