pub(super) fn lo_copy_compare() -> usize {
    let mut seed = 0x9cad7218;
    for n in 0..1_000_000 {
        let units = lo_copy_sample(&mut seed, n % 11);
        let mut expected = Vec::new();
        let mut port = Vec::new();
        units.copy_costs(|id, sum| expected.push((id.to_string(), sum)));
        units.lo_copy_port(|id, sum| port.push((id.to_string(), sum)));
        assert_eq!(port, expected);
    }
    1_000_000
}
