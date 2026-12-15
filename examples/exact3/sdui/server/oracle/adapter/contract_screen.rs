pub fn compile_plan_to_screen(
    plan: &Plan,
    screen_id: impl Into<String>,
    title: impl Into<String>,
    version: u32,
) -> Result<ContractScreenBundle, TemplateError> {
    let manifest = EnvelopeManifest::from_plan(plan);
    let digest = manifest.envelope_digest();
    let (s, p) = pack_plan(plan);
    let size = 1 + plan.nodes.len() + plan.component_uses.len();
    let mut links = vec![0; size * 3];
    let mut rows = vec![0; size * 12];
    let mut names = vec![0; size];
    let mut aux = vec![0; s.len() + 64];
    let mut pool = vec![0; s.len() * 2 + size * 128];
    let result = loop {
        let r = ss_bindings::ffi::ss_compile_plan_to_screen(
            &s, &p, &mut links, &mut names, &mut aux, &mut rows, &mut pool,
        )
        .unwrap();
        if r == 8 {
            pool.resize(pool.len() * 2, 0);
            continue;
        }
        break r;
    };
    if result >> 32 == 0 {
        let code = match result {
            1 => "UNSUPPORTED_CONDITIONAL_ARM",
            2 => "EMPTY_PLAN",
            3 => "UNSUPPORTED_COMPONENT_ARGS",
            4 => "UNSUPPORTED_MULTI_HANDLER",
            5 => "MISSING_BUTTON_ACTION",
            6 => "UNSUPPORTED_TEXT_EXPR",
            _ => "WIRE_LIMIT",
        };
        return Err(TemplateError {
            code,
            message: code.into(),
            fix: None,
        });
    }
    pool.truncate((result >> 32) as usize);
    rows.truncate(result as u32 as usize * 12);
    let screen =
        ScreenTemplate::new(screen_id, title, digest).compile_rows(version, pool, rows, 1)?;
    Ok(ContractScreenBundle { screen, manifest })
}
