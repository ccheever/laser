fn build_ios(request: &Request, profile: DistributionProfile, release: bool) -> Outcome {
    let raw = request.string("sdk");
    let dir = request.string("out");
    let mut info = [
        0,
        release as u32,
        request.flag("plan") as u32,
        request.flag("unsigned") as u32,
        cfg!(target_os = "macos") as u32,
        dir.is_some() as u32,
        raw.is_some() as u32,
        request.flag("allow-unpinned-host-pack") as u32,
    ];
    let mut sdk = None;
    let mut host = None;
    let mut metadata = None;
    let mut pack = None;
    let mut classification = Vec::new();
    let mut product = Vec::new();
    let mut error: Option<(&str, String)> = None;
    let mut buf = vec![0; 128];
    loop {
        let (code, message) = error.as_ref().map_or(("", ""), |(c, m)| (*c, m.as_str()));
        let name = sdk.map(SdkTarget::as_str).or(raw).unwrap_or_default();
        let n = k::xcli_ios_build(
            &info,
            name.as_bytes(),
            profile.as_str().as_bytes(),
            dir.unwrap_or_default().as_bytes(),
            code.as_bytes(),
            message.as_bytes(),
            &classification,
            &product,
            error.is_some(),
            &mut buf,
        )
        .unwrap();
        if n == -1 {
            let size = buf.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(size > buf.len());
            buf.resize(size, 0);
            continue;
        }
        let mut r = Reader(&buf[..usize::try_from(n).unwrap()]);
        let op = r.num();
        match op {
            0 => {
                let id = exact_diag::catalog::find(&r.text()).unwrap().id;
                let mut finding = Diagnostic::new(id, r.text());
                let lost = r.text();
                if !lost.is_empty() {
                    finding = finding.lost(lost);
                }
                let title = r.text();
                let level = if id.name == ids::BUILD_SIGNING_UNAVAILABLE.name {
                    Applicability::PossiblyWrong
                } else {
                    Applicability::None
                };
                let fix = Fix::command(title, level, (0..r.num()).map(|_| r.text()));
                assert!(r.0.is_empty());
                return Outcome::refused(vec![finding.fix(fix)]);
            }
            1 => match SdkTarget::parse(&r.text()) {
                Ok(value) => sdk = Some(value),
                Err(e) => error = Some((e.code, e.message)),
            },
            2 => host = Some((current_target(), detect_host_env(ReleasePlatform::Ios))),
            3 => match load_host_metadata_for_plan(request, sdk.unwrap()) {
                Ok(value) => metadata = Some(value),
                Err(e) => error = Some(("", e)),
            },
            4 => {
                let (host_target, host_env) = host.unwrap();
                match classify(&ClassifyRequest {
                    app_dir: &request.cwd,
                    overrides: BundleOverrides {
                        bundle_id: request.string("bundle-id"),
                        version: request.string("version"),
                        build_number: request.string("build-number"),
                    },
                    sdk: sdk.unwrap(),
                    host_target,
                    host_env,
                    development_host: metadata.as_ref().map(|(manifest, pin)| DevelopmentHost {
                        manifest,
                        part_pin: pin.as_ref(),
                    }),
                }) {
                    Ok(value) => classification = serde_json::to_vec(&value).unwrap(),
                    Err(e) => error = Some((e.code, e.message)),
                }
            }
            5 => match resolve_host_pack_for_stamp(request, sdk.unwrap()) {
                Ok(value) => pack = Some(value),
                Err(e) => error = Some(("", e)),
            },
            6 => {
                let (host_target, host_env) = host.unwrap();
                let (host_pack_dir, expected_commit, resolved_pin) = pack.take().unwrap();
                let signer = r.num();
                let allow_unpinned_host_pack = r.num() != 0;
                let out_dir = request.cwd.join(r.text());
                let sign = |bundle: &Path, entitlements: &Path| {
                    sign_bundle(bundle, entitlements, std::process::Command::status)
                };
                match stamp_with_signer(
                    &StampRequest {
                        app_dir: &request.cwd,
                        host_pack_dir: &host_pack_dir,
                        out_dir: &out_dir,
                        sdk: sdk.unwrap(),
                        host_target,
                        host_env,
                        expected_commit: expected_commit.as_deref(),
                        allow_unpinned_host_pack,
                        bundle_id_override: request.string("bundle-id"),
                        version_override: request.string("version"),
                        build_number_override: request.string("build-number"),
                        part_pin: resolved_pin.as_ref(),
                    },
                    |event| emit_step_event(&event),
                    (signer == 1).then_some(&sign as &SignBundle),
                ) {
                    Ok(value) => {
                        classification = serde_json::to_vec(&value.classification).unwrap();
                        product = serde_json::to_vec(&json!({
                            "signed": value.product.signed,
                            "unpinned_host_pack": value.product.unpinned_host_pack,
                            "bundle": value.bundle_path.display().to_string(),
                            "entitlements_path": value.entitlements_path.display().to_string(),
                            "cohort_path": value.cohort_path.display().to_string(),
                            "product_path": value.product_path.display().to_string(),
                            "build_record_path": value.build_record_path.display().to_string(),
                            "steps": value.build_record.steps
                        }))
                        .unwrap();
                    }
                    Err(e) => error = Some((e.code, e.to_string())),
                }
            }
            7 => return Outcome::refused(vec![signing_unavailable(host.unwrap().0.tag())]),
            8 => {
                let len = r.num();
                return Outcome::new(
                    serde_json::from_slice(r.take(len)).unwrap(),
                    std::str::from_utf8(r.0).unwrap(),
                );
            }
            _ => unreachable!(),
        }
        assert!(r.0.is_empty());
        info[0] = op as u32;
    }
}
