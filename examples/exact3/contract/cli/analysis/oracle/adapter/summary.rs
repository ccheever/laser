fn summarize(plan: &Plan, check: &Check<'_>) -> Termination {
    let (bits, steps, instances, maxima) = columns(plan, check);
    let mut fields = [0; 8];
    assert!(
        cli_k::termination::cli_termination_summary(
            &bits,
            &steps,
            &instances,
            &maxima,
            check.iteration_sites().try_into().unwrap(),
            0,
            1,
            &mut fields
        )
        .unwrap()
    );
    assert_eq!((fields[0], fields[7]), (0, 1));
    Termination {
        coverage: check.coverage(),
        list_sites: fields[1] as usize,
        list_loops: fields[2] as usize,
        render_loops: fields[3] as usize,
        max_list_steps: fields[4],
        max_render_rows: fields[5],
        declared_maxima: fields[6] as usize,
        ..Termination::default()
    }
}
