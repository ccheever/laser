use exact_core::layout_seam::LayoutRefusalKey::*;
pub fn collect() {
    let mut keys = vec![];
    for key in [
        GridTrackLimit,
        WritingMode,
        PositionedBlockAlignment,
        UnlinkedFlex,
        UnlinkedGrid,
        UnlinkedInline,
        UnlinkedColumns,
        UnlinkedSolver,
        Space,
        Fragmentation,
        Length,
        Leaf,
        Node,
        FontRange,
    ] {
        keys.extend([
            key.key().len() as u8,
            match key.fix() {
                "limit the grid to 4,096 tracks per axis" => 1,
                "keep each font size at or under 3,355,443 points" => 2,
                "repair the plan or launch URL, or regenerate its evaluator links" => 0,
                _ => unreachable!(),
            },
        ]);
        keys.extend(key.key().as_bytes());
    }
    std::fs::write("refusal.bin", keys).unwrap();
    let mut rows = Vec::new();
    for x in [
        0.,
        -1.,
        1. / 128.,
        1. / 256.,
        17.6f32 as f64,
        3355442.75,
        3355443. - 1. / 64.,
        3355443.,
        3355443. + 1. / 64.,
        3355443.25,
        i32::MAX as f64 / 64.,
        f32::MAX as f64,
        f64::INFINITY,
        f64::NAN,
    ] {
        let result = exact_core::style_ir::range::font_size(x)
            .map(|r| ((r.units as u64) << 32) | u64::from(r.precise))
            .unwrap_or(1 << 63);
        rows.extend(x.to_bits().to_le_bytes());
        rows.extend(result.to_le_bytes());
    }
    std::fs::write("font_range.bin", rows).unwrap();
}
