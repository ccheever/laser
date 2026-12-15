#[doc(hidden)]
pub fn diag_usage(v: &serde_json::Value) -> Failure {
    Failure::Usage(
        exact_diag::catalog::find(v[0].as_str().unwrap())
            .unwrap()
            .id,
        v[1].as_str().unwrap().into(),
    )
}
pub fn build_request(request: &Request) -> Outcome {
    build_request_from(
        request,
        &root().join(diag_text(61, "", "")),
        build::prepare_catalogue,
    )
}
fn build_request_from(
    request: &Request,
    source: &Path,
    prebuild: fn(bool) -> Result<PathBuf>,
) -> Outcome {
    let v: serde_json::Value = diag_call(
        50,
        serde_json::to_vec(&(request.host, &request.target, &request.flags)).unwrap(),
    );
    if v[0] != "build_preparing" {
        return diag_usage(&v).outcome();
    }
    let options = build::Options {
        simulator: v[1].as_bool().unwrap(),
        development: v[2].as_bool().unwrap(),
        reference: v[3].as_bool().unwrap(),
    };
    let mut job = DiagEffects::open(10, 0);
    assert_eq!(job.op(), 28);
    let product =
        build::build_preparing(options, source, prebuild).and_then(|p| build::outcome(&p));
    job.complete(0, u64::from(product.is_err()), 0);
    product.unwrap_or_else(Failure::outcome)
}
pub fn test_request(request: &Request) -> Outcome {
    let v: serde_json::Value = diag_call(
        51,
        serde_json::to_vec(&(request.host, &request.target)).unwrap(),
    );
    if v[0] != "qualify" {
        return diag_usage(&v).outcome();
    }
    let mut job = DiagEffects::open(11, 0);
    assert_eq!(job.op(), 28);
    let result = qualify();
    job.complete(0, u64::from(result.is_err()), 0);
    result.unwrap_or_else(Failure::outcome)
}
pub fn qualify() -> Result<Outcome> {
    let path = root().join(diag_text(60, "", ""));
    let suite: Vec<String> = diag_call(20, b"[0]".to_vec());
    let mut output = None;
    let mut bytes = Vec::new();
    let mut job = [0; 17];
    let mut done = [0; 8];
    let mut error = None;
    let mut n = 0;
    loop {
        assert_eq!(
            diag_k::at_qualification_step(&mut job, &done[..n]).unwrap(),
            0
        );
        if job[8] != 0 {
            break;
        }
        n = 8;
        done = [0; 8];
        done[..4].copy_from_slice(&job[9..13]);
        let response = match job[3] {
            4 => {
                done[4] = u64::from(path.exists());
                Ok(())
            }
            9 => fs::remove_file(&path),
            21 => tool_command(&suite[0])
                .args(&suite[1..])
                .current_dir(root())
                .output()
                .map(|o| output = Some(o)),
            8 => fs::read(&path).map(|v| bytes = v),
            _ => unreachable!(),
        };
        if let Err(e) = response {
            done[5] = e.raw_os_error().unwrap_or(-1) as u64;
            error = Some(e);
        }
    }
    if let Some(e) = error {
        return Err(match job[2] {
            21 => Failure::Environment(diag_text(64, e.to_string(), "")),
            8 => Failure::Internal(diag_text(65, e.to_string(), lossy(&output.unwrap().stderr))),
            _ => e.to_string().into(),
        });
    }
    let output = output.unwrap();
    let status = (!output.status.success()).then(|| output.status.to_string());
    let mut v = diag_qualification(&bytes, status.as_deref())?;
    let mut artifacts = Vec::new();
    for path in v[1].as_array().unwrap() {
        artifacts.push(artifact(
            &root().join(path.as_str().ok_or_else(|| diag_text(63, "", ""))?),
        )?);
    }
    if let Some(message) = v[2].as_str() {
        return Err(message.into());
    }
    let findings = serde_json::from_value(v[5].take()).unwrap();
    Ok(Outcome {
        result: v[3].take(),
        text: v[4].as_str().unwrap().into(),
        findings,
        artifacts,
        next: Vec::new(),
    })
}

#[doc(hidden)]
pub fn diag_qualification(raw: &[u8], status: Option<&str>) -> Result<serde_json::Value> {
    let mut cap = raw.len().max(128);
    loop {
        let mut doc = vec![0; cap];
        let mut error = vec![0; cap];
        let n = diag_k::at_qualification_decode(
            raw, &mut doc, &mut vec![0; cap], &mut vec![0; 4 * cap + 4], &mut error
        ).unwrap();
        if n < 0 {
            error.truncate((-n) as usize);
            return Err(String::from_utf8(error).unwrap().into());
        }
        if n == 0 {
            cap = cap.checked_mul(2).unwrap();
            continue;
        }
        doc.truncate(n as usize);
        let mut args = vec![b'['];
        args.extend(doc);
        args.push(b',');
        args.extend(serde_json::to_vec(&status).unwrap());
        args.push(b']');
        return Ok(diag_call(52, args));
    }
}
