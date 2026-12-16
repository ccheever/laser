// A final non-power-of-two loan reaches the binding's full range.
fn scene_growth(n:usize)->usize {
    assert!(n<u32::MAX as usize,"scene output exceeds one ABI byte slice");
    n.saturating_mul(2).min(u32::MAX as usize)
}
