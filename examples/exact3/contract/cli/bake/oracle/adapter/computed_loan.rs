use exact_kernel_style::{Direction, StyleId, StyleMask, StyleProps, style_tree::StyleNodeRef};

pub fn mask(m: &StyleMask) -> u32 {
    u32::from(m.has(StyleId::Direction)) | (u32::from(m.has(StyleId::FontSize)) << 1)
}

pub fn pair(s: &StyleProps) -> [u32; 2] {
    [u32::from(matches!(s.direction, Direction::Rtl)), s.font_size.to_bits()]
}

pub fn doc(style: &StyleProps) -> Vec<u8> {
    let [dir, size] = pair(style);
    [mask(&style.mask), dir, size].into_iter().flat_map(u32::to_le_bytes).collect()
}

pub fn append(input: &mut Vec<u8>, node: StyleNodeRef<'_>,
              platform: [Option<&StyleProps>; 2], bare: Option<&StyleProps>) {
    let [dir, size] = pair(node.style);
    let [x, y] = platform;
    let [td, ts] = bare.map_or([0; 2], pair);
    let start = u32::from(x.is_some()) | (u32::from(y.is_some()) << 1);
    let row = [mask(&node.style.mask), mask(&node.style.written), start,
               bare.map_or(0, |s| mask(&s.mask)), dir, size,
               x.map_or(0, |s| pair(s)[0]), y.map_or(0, |s| pair(s)[1]), td, ts];
    input.extend(row.into_iter().flat_map(u32::to_le_bytes));
}
