fn k_rows(
    boxes: &[BoxStyle],
    parent: impl Fn(usize) -> Option<usize>,
    cols: impl Fn(usize) -> Option<usize>,
) -> alloc::vec::Vec<u32> {
    let mut rows = alloc::vec::Vec::with_capacity(boxes.len() * 13);
    for (i, b) in boxes.iter().enumerate() {
        // The plan's track count is read only for a box K says is a grid.
        let columns = if core_k::core_box_style_grid(&b.k.0).unwrap() {
            cols(i).map_or(0, |n| u32::try_from(n).unwrap_or(u32::MAX))
        } else {
            0
        };
        let at = rows.len();
        rows.resize(at + 13, 0);
        assert!(core_k::core_box_style_facts(
            &b.k.0,
            parent(i).map_or(u32::MAX, |p| p as u32),
            columns,
            b.meta(),
            b.literal_colour.map_or(0, |v| 1 + v as u32),
            b.fixed_border_colours.into(),
            &mut rows[at..],
        )
        .unwrap());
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
