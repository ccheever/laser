// Environment, file and toolchain services retain their typed handles.
// Each completion is supplied once. The K transcript selects the next call.
fn host_pack(
    request: &Request,
    sdk: SdkTarget,
    stamp: bool,
) -> Result<
    (
        Option<HostPackManifest>,
        Option<PathBuf>,
        Option<String>,
        Option<HostPartPin>,
    ),
    String,
> {
    let explicit = request.string("host-pack");
    let sim = matches!(sdk, SdkTarget::Simulator);
    let mut answers = Vec::<u32>::new();
    let mut root = None;
    let mut core = None;
    let mut pin = None;
    let mut path = None;
    let mut metadata = None;
    let mut installed = None;
    let mut directory = None;
    let mut started = None;
    let mut step = String::new();
    let mut fetched = 0;
    let mut error = None;
    loop {
        let mut words = [0; 4];
        let mut buf = [0; 128];
        let n = k::xcli_host_pack(
            stamp,
            sim,
            explicit.is_some(),
            &answers,
            fetched,
            &mut words,
            &mut buf,
        )
        .unwrap();
        let text = std::str::from_utf8(&buf[..usize::try_from(n).unwrap()]).unwrap();
        let mut reply = 1;
        match words[0] {
            1 => {
                root = std::env::var_os("EXACT_TOOLCHAIN_ROOT").map(PathBuf::from);
                reply |= (root.is_some() as u32) << 1;
                reply |= (root.as_ref().and_then(|p| p.parent()).is_some() as u32) << 2;
            }
            2 => match exact_toolchain::manifest(root.as_ref().unwrap()) {
                Ok(value) => core = Some(value),
                Err(e) => error = Some(e.to_string()),
            },
            3 => {
                pin = core.as_ref().unwrap().parts.get(text).map(|p| HostPartPin {
                    part: text.into(),
                    sha256: p.sha256.clone(),
                    archive_bytes: p.archive_bytes,
                });
                reply |= (pin.is_some() as u32) << 1;
            }
            4 => {
                let file = root.as_ref().unwrap().join(text);
                reply |= (file.is_file() as u32) << 1;
                path = Some(file);
            }
            5 => {
                let file = root
                    .as_ref()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .join(&pin.as_ref().unwrap().sha256)
                    .join(text);
                reply |= (file.is_file() as u32) << 1;
                path = Some(file);
            }
            6 | 7 => {
                if words[0] == 6 {
                    path = Some(request.cwd.join(explicit.unwrap()).join(text));
                }
                match HostPackManifest::load_metadata_only(path.as_ref().unwrap()) {
                    Ok(value) => metadata = Some(value),
                    Err(e) => error = Some(e.to_string()),
                }
            }
            8 => {
                step = text.into();
                emit_step_event(&StepEvent::start(&step));
                started = Some(Instant::now());
            }
            9 => {
                let usage = match words[1] {
                    2 => exact_toolchain::Use::IosDeviceStamp,
                    3 => exact_toolchain::Use::IosSimStamp,
                    _ => unreachable!(),
                };
                match exact_toolchain::install_core_parts(
                    root.as_ref().unwrap(),
                    core.as_ref().unwrap(),
                    usage,
                    &request.cwd,
                ) {
                    Ok(value) => installed = Some(value),
                    Err(e) => error = Some(e.to_string()),
                }
            }
            10 => {
                if let Some(entry) = installed.as_ref().unwrap().get(text) {
                    reply |= 2;
                    fetched = entry.fetched_bytes;
                    directory = Some(entry.directory.clone());
                }
            }
            11 => {
                let status = match text {
                    "reused" => "reused",
                    "rebuilt" => "rebuilt",
                    _ => unreachable!(),
                };
                emit_step_event(&StepEvent::done(
                    &step,
                    status,
                    started.unwrap().elapsed().as_millis() as u64,
                ));
            }
            12..=15 => {
                if words[0] == 12 {
                    metadata = Some(HostPackManifest::default_for(sdk));
                }
                if words[0] == 14 {
                    directory = Some(request.cwd.join(explicit.unwrap()));
                }
                let commit = (words[3] == 1).then(|| core.unwrap().commit);
                return Ok((metadata, directory, commit, pin.filter(|_| words[2] == 1)));
            }
            16 | 17 => return Err(text.to_owned()),
            18 => return Err(error.unwrap()),
            _ => unreachable!(),
        }
        answers.push(if error.is_some() { 0 } else { reply });
    }
}
fn load_host_metadata_for_plan(
    request: &Request,
    sdk: SdkTarget,
) -> Result<(HostPackManifest, Option<HostPartPin>), String> {
    host_pack(request, sdk, false).map(|(m, _, _, pin)| (m.unwrap(), pin))
}
fn resolve_host_pack_for_stamp(
    request: &Request,
    sdk: SdkTarget,
) -> Result<(PathBuf, Option<String>, Option<HostPartPin>), String> {
    host_pack(request, sdk, true).map(|(_, dir, commit, pin)| (dir.unwrap(), commit, pin))
}
