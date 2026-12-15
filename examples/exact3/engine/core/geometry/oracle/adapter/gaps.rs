fn k_rows(
    boxes: &[BoxStyle],
    parent: impl Fn(usize) -> Option<usize>,
    cols: impl Fn(usize) -> Option<usize>,
) -> alloc::vec::Vec<u32> {
    let mut rows = alloc::vec::Vec::with_capacity(boxes.len() * 13);
    for (i, b) in boxes.iter().enumerate() {
        let s = &b.style;
        let mut sides = 0;
        for (j, w) in s.painted_border().iter().enumerate() {
            if *w > 0. && s.border_style[j] != 3 {
                sides |= 1u8 << j;
            }
        }
        let constrained = b.computed_limit || b.computed_root_edge || s.limits != [[V::Auto; 2]; 2];
        let caption = (b.captioned as u32)
            | ((b.directed as u32) << 1)
            | ((b.aligned as u32) << 2)
            | ((b.text as u32) << 3);
        let columns = if s.display == crate::style_ir::Display::Grid {
            cols(i).unwrap_or(0)
        } else {
            0
        };
        rows.extend([
            parent(i).map_or(u32::MAX, |p| p as u32),
            s.display as u32,
            s.position as u32,
            s.align_self as u32,
            (s.height == V::Auto) as u32,
            b.computed_block_offset as u32,
            u32::try_from(columns).unwrap_or(u32::MAX),
            s.relative as u32,
            constrained as u32 + 2 * b.fills_viewport() as u32,
            caption,
            b.leaf as u32 + 2 * b.plain_text as u32,
            b.literal_colour.map_or(0, |v| 1 + v as u32),
            (sides & !b.fixed_border_colours) as u32,
        ]);
    }
    rows
}
pub fn caption_gaps(
    boxes: &[BoxStyle],
    parent: impl Fn(usize) -> Option<usize>,
    mut gap: impl FnMut(usize, usize),
) {
    let mut out = alloc::vec![0;boxes.len()];
    assert!(core_k::core_caption_gaps(&k_rows(boxes, parent, |_| None), &mut out).unwrap());
    for (i, j) in out.into_iter().enumerate() {
        if j != u32::MAX {
            gap(i, j as usize)
        }
    }
}
pub enum PositionedGap {
    PaintOrder,
    ViewportGeometry { constrained: bool },
}
pub fn paint_gaps(
    boxes: &[BoxStyle],
    parent: impl Fn(usize) -> Option<usize>,
    mut gap: impl FnMut(usize, PositionedGap),
) {
    let mut out = alloc::vec![0;boxes.len()];
    assert!(core_k::core_paint_gaps(&k_rows(boxes, parent, |_| None), &mut out).unwrap());
    for (i, j) in out.into_iter().enumerate() {
        match j {
            0 => (),
            1 => gap(i, PositionedGap::PaintOrder),
            2 | 3 => gap(
                i,
                PositionedGap::ViewportGeometry {
                    constrained: j == 3,
                },
            ),
            _ => unreachable!(),
        }
    }
}
pub fn viewport_edge(p: P) -> bool {
    core_k::core_viewport_edge(p.0 as u32).unwrap()
}
pub fn solver_gaps(
    boxes: &[BoxStyle],
    parent: impl Fn(usize) -> Option<usize>,
    cols: impl Fn(usize) -> Option<usize>,
    mut gap: impl FnMut(&'static str),
) {
    use super::driver::LayoutRefusalKey as Key;
    let n = boxes.len();
    let mut out = alloc::vec![0;n*3];
    let end = core_k::core_solver_gaps(&k_rows(boxes, parent, cols), &mut out).unwrap() as usize;
    for &j in &out[n..end] {
        gap(match j {
            1 => "layout.positioned-percent-block-offset",
            2 => Key::PositionedBlockAlignment.key(),
            3 => Key::GridTrackLimit.key(),
            _ => unreachable!(),
        });
    }
}
#[cfg(test)]
fn grid_track_limit(children: usize, tracks: [usize; 2], minor: usize) -> bool {
    core_k::core_grid_limit(
        children as u64,
        tracks[minor] as u64,
        tracks[1 - minor] as u64,
    )
    .unwrap()
}
pub fn tree_gaps(
    boxes: &[BoxStyle],
    parent: impl Fn(usize) -> Option<usize>,
    repeat: impl Iterator<Item = usize>,
    role: bool,
    mut gap: impl FnMut(&str),
) {
    let ids = repeat.map(|n| n as u32).collect::<alloc::vec::Vec<_>>();
    let n = boxes.len();
    let mut out = alloc::vec![0;n*6+ids.len()];
    let end = core_k::core_tree_gaps(&k_rows(boxes, parent, |_| None), &ids, role, &mut out)
        .unwrap() as usize;
    for &j in &out[n * 3..end] {
        gap(match j {
            1 => "regions.container",
            2 => "nodes.parent.non-container",
            3 => "paint.border-current-colour",
            4 => "layout.depth",
            _ => unreachable!(),
        });
    }
}
