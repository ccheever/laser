pub(super) fn prepare(
    app: &Path,
    out: &Path,
    options: Options,
    drawers: Vec<String>,
    kind: ResidentKind,
    has_undrawn: bool,
    plan: &exact_plan::Plan,
) -> Result<CanvasProduct> {
    use crate::ffi as k;
    let config = Configuration::for_plan(plan);
    let mut state = [0; 6];
    let mut action = k::at_canvas_begin(1, &mut state).unwrap();
    let mut error = None;
    let mut manifest = PathBuf::new();
    let mut target = PathBuf::new();
    let mut flags = String::new();
    let mut lock = None;
    let mut args = Vec::new();
    let mut cargo = None;
    let mut output = String::new();
    let mut selected = PathBuf::new();
    let archive = out.join(canvas_request(12));
    let mut id = String::new();
    let mut fields = [0u8; 13];
    while action != 0 {
        let mut present = false;
        let host_error = |e: std::io::Error| {
            canvas_bytes(|dst| k::at_canvas_failure(action, e.to_string().as_bytes(), dst))
        };
        let completion: Result<()> = (|| {
            match action {
                1 => manifest = write_shim(app, out, kind, has_undrawn)?,
                2 => {
                    if let Some(dir) = std::env::var_os(canvas_request(8)) {
                        target = PathBuf::from(dir).join(canvas_request(10));
                        present = true;
                    }
                }
                3 => {
                    if let Some(dir) = std::env::var_os(canvas_request(9)) {
                        target = PathBuf::from(dir).with_file_name(canvas_request(10));
                        present = true;
                    }
                }
                4 => target = product_directory(&canvas_request(10)),
                5 => fs::create_dir_all(&target).map_err(host_error)?,
                6 => {
                    lock = Some(
                        fs::OpenOptions::new()
                            .create(true)
                            .truncate(false)
                            .write(true)
                            .open(target.join(canvas_request(11)))
                            .map_err(host_error)?,
                    )
                }
                7 => lock.as_ref().unwrap().lock().map_err(host_error)?,
                8 => {
                    flags = config.rust_flags(kind, options.development);
                    args = cargo_args(
                        &[&canvas_request(15)],
                        catalogue::target(options.simulator),
                        &target,
                        &manifest,
                        &flags,
                    )?;
                }
                9 => cargo = Some(catalogue::device_cargo(&root(), &target, &mut args)?),
                10 => {
                    output = catalogue::run_recipe_command(
                        &root(),
                        cargo.take().unwrap(),
                        &canvas_request(18),
                        &args,
                    )?
                }
                11 => selected = product_archive(&output, &manifest)?,
                12 => {
                    fs::copy(&selected, &archive).map_err(host_error)?;
                }
                13 => id = contract::Manifest::read(app)?.id,
                14 => {
                    k::at_canvas_fields(id.as_bytes(), config.bits(), &mut fields).unwrap();
                }
                15 => drop(lock.take()),
                _ => panic!("invalid Canvas job"),
            }
            Ok(())
        })();
        let ok = completion.is_ok();
        if let Err(e) = completion {
            error = Some(e);
        }
        action = k::at_canvas_complete(1, state[1], action.into(), ok, present, false, &mut state)
            .unwrap();
    }
    if let Some(e) = error {
        return Err(e);
    }
    assert_eq!(state[5], 1);
    Ok(CanvasProduct {
        archive,
        rust_flags: flags,
        drawers,
        rust_features: canvas_bytes(|dst| k::at_canvas_features(kind.calls(), dst)),
        fixture: fields[0] != 0,
        images: fields[1] != 0,
        clock: fields[2] != 0,
        field_events: fields[3] != 0,
        secure_field: fields[4] != 0,
        field_change: fields[5] != 0,
        field_submit: fields[6] != 0,
        field_keys: fields[7] != 0,
        hover: fields[8] != 0,
        accessibility_hidden: fields[9] != 0,
        status_announcements: fields[10] != 0,
        authored_inert: fields[11] != 0,
        prompt_fields: fields[12] != 0,
    })
}
