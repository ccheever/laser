pub(crate) fn format_op(op: MathOp) -> String {
    let mut dst = [0; 128];
    let n = ffi::cl_format_op(&math_words(op), &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
pub(crate) fn reads_env(ops: &[MathOp]) -> bool {
    let tags = ops
        .iter()
        .map(|&op| math_words(op)[0] as u8)
        .collect::<Vec<_>>();
    ffi::cl_reads_env(&tags).unwrap()
}
pub(crate) fn combine(kind: u32, ops: &mut Vec<MathOp>, fixed: u16) -> Option<u16> {
    let mut dst = [0; 5];
    let n = ffi::cl_combine(kind, fixed.into(), size(ops.len()), &mut dst).unwrap();
    if n == 0 {
        return None;
    }
    assert_eq!(dst[0], 1);
    ops.push(MathOp::InputPx);
    if n == 1 {
        return None;
    }
    let a = dst[2] as u16;
    let b = dst[3] as u16;
    ops.push(match dst[1] {
        21 => MathOp::Sum(a, b),
        25 => MathOp::Min(a, b),
        26 => MathOp::Max(a, b),
        _ => unreachable!(),
    });
    Some(dst[4] as u16)
}
