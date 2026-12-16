fn build_macos(
    request: &Request,
    profile: DistributionProfile,
    release: bool,
    dmg: bool,
    sign_identity: Option<&str>,
) -> Outcome {
    let notary = request.string("notary-profile");
    let pack = request.string("host-pack").map(|p| request.cwd.join(p));
    let mut info = [
        0,
        release as u32,
        dmg as u32,
        request.flag("plan") as u32,
        request.flag("unsigned") as u32,
        request.string("sign-identity").is_some() as u32,
        notary.is_some() as u32,
        pack.is_some() as u32,
        request.flag("export-host-pack") as u32,
        request.flag("allow-unpinned-host-pack") as u32,
        cfg!(target_os = "macos") as u32,
        0,
        0,
        0,
        0,
    ];
    let mut tag = "";
    let mut product = Vec::new();
    let mut failure = None;
    let mut buf = vec![0; 128];
    loop {
        let n = k::xcli_macos(
            &info,
            tag.as_bytes(),
            profile.as_str().as_bytes(),
            sign_identity.unwrap_or_default().as_bytes(),
            notary.unwrap_or_default().as_bytes(),
            &product,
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
            1 => {
                tag = current_target().tag();
                let env = detect_host_env(ReleasePlatform::Macos);
                info[11] = env.has_xcode as u32;
                info[12] = env.has_remote_ios_host as u32;
                info[0] = 1;
            }
            2 | 3 | 10 => return build_error(&mut r, op),
            4 => return Outcome::refused(vec![signing_unavailable(tag)]),
            5 => {
                let selected = r.text();
                let suffix = r.text();
                let options = exact_macos::MacosBuildOptions {
                    release,
                    unsigned: info[4] != 0,
                    out_dir: request.string("out").map(|p| request.cwd.join(p)),
                    bundle_id_override: request.string("bundle-id").map(str::to_owned),
                    version_override: request.string("version").map(str::to_owned),
                    build_number_override: request.string("build-number").map(str::to_owned),
                    signing_identity: sign_identity.map(str::to_owned),
                };
                let artifacts = exact_macos::package::ReleaseOptions {
                    dmg,
                    notary_profile: notary.map(|_| selected.as_str()),
                    host_pack: pack.as_deref(),
                    export_host_pack: info[8] != 0,
                };
                match exact_macos::build::build_artifacts(&request.cwd, &options, &artifacts) {
                    Ok((app, package)) => {
                        let path = if suffix.is_empty() {
                            pack.clone()
                        } else {
                            app.bundle.parent().map(|d| d.join(suffix))
                        };
                        info[13] = app.hardened_runtime as u32;
                        info[14] = package.as_ref().is_some_and(|p| p.hardened_runtime) as u32;
                        product=serde_json::to_vec(&json!({
                            "macos_host_pack":path,"plan_digest":app.plan_digest,
                            "dsym_archive":app.dsym_archive.as_ref().map(|p|p.display().to_string()),
                            "dmg":package.as_ref().map(|p|p.dmg.display().to_string()),
                            "dmg_bytes":package.as_ref().map(|p|p.dmg_bytes),
                            "signed":app.signed,"bundle":app.bundle.display().to_string()
                        })).unwrap();
                        info[0] = 2;
                    }
                    Err(exact_macos::build::BuildError::Admission(e)) => {
                        info[0] = 3;
                        product = e.into_bytes();
                    }
                    Err(exact_macos::build::BuildError::Presentation(e)) => {
                        info[0] = 4;
                        failure = Some(e);
                    }
                    Err(exact_macos::build::BuildError::Tool(e)) => {
                        info[0] = 5;
                        product = e.into_bytes();
                    }
                }
            }
            6 => {
                let len = r.num();
                return Outcome::new(
                    serde_json::from_slice(r.take(len)).unwrap(),
                    std::str::from_utf8(r.0).unwrap(),
                );
            }
            7 => {
                let id = exact_diag::catalog::find(&r.text()).unwrap().id;
                let diagnostic = Diagnostic::new(id, r.text());
                let fix = Fix::command(
                    r.text(),
                    Applicability::None,
                    (0..r.num()).map(|_| r.text()),
                );
                assert!(r.0.is_empty());
                return Outcome::refused(vec![diagnostic.fix(fix)]);
            }
            8 => return macos_build_refusal(&request.cwd, *failure.take().unwrap()),
            _ => unreachable!(),
        }
        assert!(r.0.is_empty());
    }
}
