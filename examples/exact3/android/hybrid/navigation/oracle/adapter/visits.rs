fn ah_visit_view(bank: &[u64]) -> &[u64] {
    let count = u32::try_from(bank.len()).unwrap();
    let n = crate::ah_k::ah_popped_view(count, count, 0).unwrap();
    assert!(n <= u64::from(count));
    &bank[..n as usize]
}
