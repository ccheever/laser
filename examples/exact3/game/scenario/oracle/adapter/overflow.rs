// Rust exposes no stable cfg for -C overflow-checks. K computes the wrapped
// value and signals overflow. Only at that point ask this compilation unit
// to apply its arithmetic policy, before the next effect or publication.
#[inline(never)]
fn scenario_overflow() {
    let _ = std::hint::black_box(std::hint::black_box(u64::MAX) + 1);
}
