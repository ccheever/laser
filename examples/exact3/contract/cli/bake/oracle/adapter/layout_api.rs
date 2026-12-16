/// The public testing API lends a caller-owned map. Stage just this
/// layout in K and copy its returned rows into the caller's destination.
pub fn compute_layout(
    tree: &StyleTree,
    root: u32,
    width: f32,
    height: f32,
    frames: &mut std::collections::HashMap<u32, Frame>,
) -> Result<(), String> {
    compute_layout_with_text(tree, root, width, height, None, frames)
}

/// Lay out the root with optional fixed text metrics and copy its absolute frames.
pub fn compute_layout_with_text(
    tree: &StyleTree,
    root: u32,
    width: f32,
    height: f32,
    fixed_text: Option<(f32, f32)>,
    frames: &mut std::collections::HashMap<u32, Frame>,
) -> Result<(), String> {
    let mut result = super::Projection::new();
    compute_projected_with_text(tree, root, width, height, fixed_text, &mut result)?;
    // No sites or roots are present in this fresh frame-only loan.
    frames.extend(result.0[12..].chunks_exact(20).map(|row| {
        let value = |p| f32::from_bits(super::word(row, p));
        let frame = Frame {
            x: value(4),
            y: value(8),
            width: value(12),
            height: value(16),
        };
        (super::word(row, 0), frame)
    }));
    Ok(())
}
