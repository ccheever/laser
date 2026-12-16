fn prepare_templates(
    plan: &Plan,
    terminal: bool,
) -> Result<(u32, std::collections::BTreeMap<u32, Vec<Track>>), String> {
    let inputs = plan
        .bindings
        .iter()
        .flat_map(|b| super::grid_templates::<true>(plan, &b))
        .collect::<Vec<_>>();
    let ids = inputs.iter().map(|v| v.0).collect::<Vec<_>>();
    let mut order = vec![0; inputs.len()];
    let mut state = [0; 3];
    let mut ends = vec![0; inputs.len() + 1];
    let mut words = Vec::new();
    let mut ok = false;
    loop {
        let action =
            crate::bridge::ffi::cl_grid_configure(&ids, terminal, ok, &mut state, &mut order)
                .unwrap();
        match action {
            0 => return Ok((0, Default::default())),
            1 => {
                ok = false;
                if let Some(parsed) =
                    exact_kernel_style::style::GridTracks::parse(inputs[state[0] as usize].1)
                {
                    loop {
                        match crate::bridge::ffi::cl_template_append(
                            parsed.css().as_bytes(),
                            state[0],
                            &mut ends,
                            &mut words,
                        )
                        .unwrap()
                        {
                            0 => {
                                ok = true;
                                break;
                            }
                            u32::MAX => break,
                            capacity => words.resize(capacity as usize, 0),
                        }
                    }
                }
            }
            2 | 3 => {
                let rows = order[..state[1] as usize]
                    .iter()
                    .map(|&i| {
                        let k = i as usize;
                        (
                            ids[k],
                            crate::bridge::decode_tracks(
                                &words[ends[k] as usize..ends[k + 1] as usize],
                            ),
                        )
                    })
                    .collect();
                return Ok((action, rows));
            }
            4 => return Err("unsupported grid-template-columns value".into()),
            _ => panic!("invalid grid projection"),
        }
    }
}
fn configure_with(
    plan: &Plan,
    driver: Box<dyn LayoutDriver>,
    terminal: bool,
) -> Result<Box<dyn LayoutDriver>, String> {
    let (action, rows) = prepare_templates(plan, terminal)?;
    match action {
        0 => Ok(driver),
        2 => install(driver, rows),
        3 => exact_core_layout::terminal::install_grid_templates(driver, rows),
        _ => unreachable!(),
    }
}
fn configure(plan: &Plan, driver: Box<dyn LayoutDriver>) -> Result<Box<dyn LayoutDriver>, String> {
    configure_with(plan, driver, false)
}
fn configure_terminal(
    plan: &Plan,
    driver: Box<dyn LayoutDriver>,
) -> Result<Box<dyn LayoutDriver>, String> {
    configure_with(plan, driver, true)
}
