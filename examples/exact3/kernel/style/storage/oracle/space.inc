// The K estimator returns u64 counts. Validate the entire request before
// allocating its first column or passing lengths to a u32 slice binding.
fn storage_space(length: usize) -> Option<[usize; 8]> {
    let size = u32::try_from(length).ok()?;
    let mut capacities = [0; 8];
    for (column, slot) in capacities.iter_mut().enumerate() {
        let n = laser_style::ks_build_space(size, u32::try_from(column).unwrap()).unwrap();
        *slot = usize::try_from(u32::try_from(n).ok()?).ok()?;
    }
    Some(capacities)
}
