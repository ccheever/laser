fn loan(op: u32, d: &[u32]) -> [u32; 18] {
    let mut q = [0; 18];
    flex_k::fx_s_loan(op, d, &mut q).unwrap();
    q
}
fn edit_hold(
    op: u32,
    slot: &mut Option<FragmentId>,
    id: u32,
    arena: &FragmentArena,
) -> Option<FragmentId> {
    let q = loan(op, &loan_input(*slot, id));
    *slot = (q[0] != 0).then_some(FragmentId(q[1]));
    if q[2] != 0 {
        arena.release(FragmentId(q[3]));
    }
    (q[4] != 0).then_some(FragmentId(q[5]))
}
fn read_fragment(q: [u32; 18]) -> ([U; 2], LayoutRect, Baselines, HeightProof, bool) {
    let rect = LayoutRect {
        x: u(q[2]),
        y: u(q[3]),
        width: u(q[4]),
        height: u(q[5]),
    };
    let b = Baselines {
        first: (q[8] & 1 != 0).then_some(u(q[6])),
        last: (q[8] & 2 != 0).then_some(u(q[7])),
    };
    (
        [u(q[0]), u(q[1])],
        rect,
        b,
        [
            HeightProof::Definite,
            HeightProof::Measured,
            HeightProof::Unproved,
        ][q[9] as usize],
        q[11] != 0,
    )
}
