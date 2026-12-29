pub fn sum(xs: &[u32]) -> u32 {
    let mut total: u32 = 0;
    for &x in xs {
        total = total.wrapping_add(x);
    }
    total
}
