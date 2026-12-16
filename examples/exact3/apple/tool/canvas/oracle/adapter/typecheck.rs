#[doc(hidden)]
pub fn typecheck_caltrain_canvas_inputs(compiler: &Path) -> Result<()> {
    let app = root().join(canvas_request(13));
    let mut compiled = None;
    let mut admitted = None;
    let mut selected = None;
    let mut manifest = PathBuf::new();
    let mut failed = 0;
    let mut messages = [String::new(), String::new()];
    let result =
        |kind: ResidentKind, config: Configuration, mask, u: &str, v: &str| -> Result<()> {
            let message = canvas_bytes(|dst| {
                crate::ffi::at_canvas_typecheck(
                    kind.draws(),
                    config.seek_clock,
                    mask,
                    u.as_bytes(),
                    v.as_bytes(),
                    dst,
                )
            });
            if message.is_empty() {
                Ok(())
            } else {
                Err(message.into())
            }
        };
    for op in canvas_program(1) {
        match op {
            9 => {
                compiled = Some(
                    contract::compile_path_mapped(&app.join(canvas_request(14)))
                        .map_err(|error| Failure::Compile(Box::new(error)))?,
                )
            }
            10 => {
                let (plan, map) = compiled.as_ref().unwrap();
                let (canvas, _) = resident::admit(plan, map, &app, &app, Some(compiler))?;
                admitted = Some(canvas);
            }
            11 => {
                let plan = &compiled.as_ref().unwrap().0;
                let kind = ResidentKind::for_plan(
                    &plan.encode(),
                    !admitted.as_ref().unwrap().drawers.is_empty(),
                )?;
                let config = Configuration::for_plan(plan);
                result(kind, config, 0, "", "")?;
                selected = Some((kind, config));
            }
            12 => {
                manifest = write_shim(
                    &app,
                    compiler,
                    selected.unwrap().0,
                    admitted.as_ref().unwrap().has_undrawn,
                )?
            }
            13 | 14 => {
                let i = usize::from(op - 13);
                let (kind, mut row) = selected.unwrap();
                row.seek_clock = op == 14;
                let mut args = cargo_args(
                    &[&canvas_request(16)],
                    catalogue::target(true),
                    compiler,
                    &manifest,
                    &row.rust_flags(kind, true),
                )?;
                let command = catalogue::device_cargo(&root(), compiler, &mut args)?;
                match catalogue::run_recipe_command(&root(), command, &canvas_request(18), &args) {
                    Ok(_) => eprintln!("{}", canvas_request(19 + i as u32)),
                    Err(e) => {
                        failed |= 1 << i;
                        messages[i] = e.to_string();
                    }
                }
            }
            15 => {
                let (kind, row) = selected.unwrap();
                return result(kind, row, failed, &messages[0], &messages[1]);
            }
            _ => unreachable!(),
        }
    }
    unreachable!()
}
