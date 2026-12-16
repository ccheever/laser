fn build_error(r: &mut Reader, op: usize) -> Outcome {
    let id = exact_diag::catalog::find(&r.text()).unwrap().id;
    let finding = Diagnostic::new(id, r.text());
    let finding = match op {
        0 => finding,
        1 => finding.actual(r.text()),
        2 => finding.lost(r.text()).expected(r.text()),
        3 => {
            let actual = r.text();
            let title = r.text();
            finding.actual(actual).fix(Fix::command(
                title,
                Applicability::PossiblyWrong,
                (0..r.num()).map(|_| r.text()),
            ))
        }
        10 | 14 => finding.lost(r.text()),
        _ => unreachable!(),
    };
    assert!(r.0.is_empty());
    Outcome::refused(vec![finding])
}
fn build_admitted(r: &mut Reader) -> DistributionProfile {
    serde_json::from_value(serde_json::Value::String(r.text())).unwrap()
}
fn build_driver(
    req: &Request,
    tag: &str,
    mut trace: impl FnMut(&[u32], &str, &str, usize),
) -> Outcome {
    let host = req.host;
    let profile = req.string("profile");
    let identity = req.string("sign-identity");
    let out = req.string("out");
    let mut info = [
        host.is_some() as u32,
        profile.is_some() as u32,
        req.flag("release") as u32,
        req.flag("dmg") as u32,
        identity.is_some() as u32,
        req.string("notary-profile").is_some() as u32,
        req.flag("export-host-pack") as u32,
        req.flag("plan") as u32,
        out.is_some() as u32,
        0,
    ];
    let raw = profile.unwrap_or_default();
    let mut row = vec![0; 10 + raw.len()];
    let mut stage = vec![0; 512];
    let mut parsed = vec![0; 512];
    let mut buf = vec![0; 512];
    let mut dir = out.unwrap_or_default().to_owned();
    let mut destination = PathBuf::new();
    let mut detail = String::new();
    let mut revision = String::new();
    let mut findings = Vec::new();
    let mut artifacts = Vec::new();
    loop {
        let n = k::xcli_build(
            tag.as_bytes(),
            host.unwrap_or_default().as_bytes(),
            raw.as_bytes(),
            identity.unwrap_or_default().as_bytes(),
            dir.as_bytes(),
            detail.as_bytes(),
            &info,
            &mut row,
            &mut stage,
            &mut parsed,
            &mut buf,
        )
        .unwrap();
        if n == -1 {
            let size = buf.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(size > buf.len());
            for b in [&mut stage, &mut parsed, &mut buf] {
                b.resize(size, 0)
            }
            continue;
        }
        let mut r = Reader(&buf[..usize::try_from(n).unwrap()]);
        let op = r.num();
        trace(&info, &dir, &detail, op);
        match op {
            0..=3 | 10 | 14 => return build_error(&mut r, op),
            5 => return build_ios(req, build_admitted(&mut r), r.num() != 0),
            6 => {
                let profile = build_admitted(&mut r);
                let release = r.num() != 0;
                let dmg = r.num() != 0;
                let sign = r.text();
                return build_macos(
                    req,
                    profile,
                    release,
                    dmg,
                    (!sign.is_empty()).then_some(sign.as_str()),
                );
            }
            7 => {
                assert_eq!(info[9], 0);
                info[9] = 1 + detect_host_env(ReleasePlatform::Android).has_android_sdk as u32;
            }
            8 => {
                assert_eq!(info[9], 2);
                let profile = build_admitted(&mut r);
                let release = r.num() != 0;
                let size = r.num();
                let mode = serde_json::from_slice(r.take(size)).unwrap();
                match build_android(req, release, profile, mode) {
                    Ok(out) => return out,
                    Err(error) => {
                        detail = error;
                        info[9] = 3
                    }
                }
            }
            9 | 12 => {
                let size = r.num();
                let mut result = Outcome::new(
                    serde_json::from_slice(r.take(size)).unwrap(),
                    std::str::from_utf8(r.0).unwrap(),
                );
                if op == 12 {
                    result.artifacts = artifacts;
                    result.findings = findings
                }
                return result;
            }
            11 => {
                assert_eq!(info[9], 0);
                destination = req.cwd.join(r.text());
                dir = destination.to_string_lossy().into_owned();
                match crate::build_why::revision() {
                    Ok(value) => {
                        revision = value;
                        info[9] = 5
                    }
                    Err(error) => {
                        detail = error;
                        info[9] = 4
                    }
                }
            }
            4 => {
                assert_eq!(info[9], 5);
                let options = exact_static_web::Build {
                    app: req.cwd.clone(),
                    out: destination.clone(),
                    development: r.num() != 0,
                    fragment: None,
                };
                let result = publish_web(&options, &revision);
                info[9] = if result.verdict == exact_op::Verdict::Pass {
                    6
                } else {
                    7
                };
                detail = result.text;
                artifacts = result.artifacts;
                findings = result.findings;
            }
            13 => return Outcome::refused(findings),
            _ => unreachable!(),
        }
        assert!(r.0.is_empty())
    }
}
pub fn build(request: &Request) -> Outcome {
    build_driver(request, TARGET, |_, _, _, _| {})
}
