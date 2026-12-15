fn p_rule(op: u32, d: &PInput) -> [u32; 8] {
    let mut q = [0; 8];
    flex_k::fx_p_rule(op, d, &mut q).unwrap();
    q
}
fn p_solver(tag: u32) -> Solver {
    [Solver::Block, Solver::Flex, Solver::Grid][tag as usize]
}
fn p_serial(lo: u32, hi: u32) -> u64 {
    lo as u64 | ((hi as u64) << 32)
}
