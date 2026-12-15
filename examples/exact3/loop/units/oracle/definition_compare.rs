pub fn lo_definition_compare() -> usize {
    let mut seed = 0x702af1fe;
    for i in 0..1_000_000 {
        let (unit, f) = lo_definition_sample(&mut seed, i);
        let data = lo_definition_data(&unit, f[0], f[1], f[2], f[3], f[4]);
        let result = lo_definition_run(&unit.id, &data);
        let reference = lo_definition_reference(unit, f)
            .map(|u| u.paths.iter().map(|p| p.len() as u32).collect());
        assert_eq!(result, reference);
    }
    1_000_000
}
