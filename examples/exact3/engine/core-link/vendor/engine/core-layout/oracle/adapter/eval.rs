pub fn eval_font_ops(
    ops: &[MathOp],
    root: u16,
    viewport: [f32; 2],
    root_font: f32,
    parent: f32,
) -> Option<FontCalculation> {
    let words = font_words(ops, root, viewport, root_font, parent);
    let mut stack = vec![0; 4 * ops.len()];
    let mut dst = [0; 3];
    assert_eq!(
        cl_abi::cl_eval_font_ops(&words, &mut stack, &mut dst),
        Ok(0)
    );
    (dst[0] != 0).then(|| FontCalculation {
        points: f32::from_bits(dst[1]),
        reads_root: dst[2] & 1 != 0,
        reads_parent: dst[2] & 2 != 0,
        reads_viewport: dst[2] & 4 != 0,
    })
}
