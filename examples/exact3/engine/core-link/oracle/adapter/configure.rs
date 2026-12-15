fn configure_with(
    plan: &Plan,
    driver: Box<dyn LayoutDriver>,
    terminal: bool,
) -> Result<Box<dyn LayoutDriver>, String> {
    let inputs = plan
        .bindings
        .iter()
        .flat_map(|b| super::grid_templates::<true>(plan, &b))
        .collect::<Vec<_>>();
    let ids = inputs.iter().map(|v| v.0).collect::<Vec<_>>();
    let mut order = vec![0; inputs.len()];
    let mut state = [0; 3];
    let mut values = Vec::new();
    let mut ok = false;
    loop {
        let action =
            crate::bridge::ffi::cl_grid_configure(&ids, terminal, ok, &mut state, &mut order)
                .unwrap();
        match action {
            0 => return Ok(driver),
            1 => {
                let value = tracks(inputs[state[0] as usize].1);
                ok = value.is_some();
                values.push(value);
            }
            2 | 3 => {
                let rows = order[..state[1] as usize]
                    .iter()
                    .map(|&i| {
                        let k = i as usize;
                        (ids[k], values[k].take().unwrap())
                    })
                    .collect();
                return match action {
                    2 => install(driver, rows),
                    _ => exact_core_layout::terminal::install_grid_templates(driver, rows),
                };
            }
            4 => return Err("unsupported grid-template-columns value".into()),
            _ => panic!("invalid grid projection"),
        }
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
