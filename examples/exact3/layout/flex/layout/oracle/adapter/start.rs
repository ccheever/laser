fn layout_call(op: u32, d: &[u32]) -> [u32; 16] {
    let mut q = [0; 16];
    flex_k::fx_layout_start(op, d, &mut q).unwrap();
    q
}
fn layout_initial(q: &[u32]) -> Phase {
    match q[0] {
        0 => Phase::CheckText {
            inline_size: q[1] != 0,
        },
        1 => Phase::ResumeCheck,
        2 => Phase::InlineSize,
        4 => Phase::Collect,
        23 => Phase::Finish,
        _ => unreachable!(),
    }
}
