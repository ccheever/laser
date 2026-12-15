fn lo_time_compare() -> usize {
    let mut seed = 0x9cad7218;
    for i in 0..1_000_000 {
        let u = lo_time_sample(&mut seed, i);
        assert_eq!(
            lo_time(&u),
            check_timing_inputs(&u),
            "{} {:?} {:?} {:?} {:?} {:?}",
            i,
            u.paths,
            u.check,
            u.prepare,
            u.build_prepare,
            (u.tool_build, u.requires)
        );
    }
    1_000_000
}
