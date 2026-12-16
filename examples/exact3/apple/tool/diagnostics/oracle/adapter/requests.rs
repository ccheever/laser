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
    let mut w = Loan::tuple(3);
    w.option(request.host.as_ref(), |w, s| w.string(s));
    w.option(request.target.as_ref(), |w, s| w.string(s));
    w.row(7, 2 * request.flags.len() as u64);
    for (name, flag) in &request.flags {
        w.string(name);
        w.row(1, *flag as u64);
    }
    let v = w.call(50);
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
    let mut w = Loan::tuple(2);
    w.option(request.host.as_ref(), |w, s| w.string(s));
    w.option(request.target.as_ref(), |w, s| w.string(s));
    let v = w.call(51);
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
    let suite = list(&project(&diag_bytes(20, b"[0]")), word);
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
            8 => {
                let mut w = Loan::tuple(1);
                w.string(&e.to_string());
                let err = lossy(&output.unwrap().stderr);
                Failure::Internal(assemble(&w.call(65), "", &err, PIECE))
            }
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
    let findings = list(&v[5], finding);
    Ok(Outcome {
        result: v[3].take(),
        text: v[4].as_str().unwrap().into(),
        findings,
        artifacts,
        next: Vec::new(),
    })
}

#[doc(hidden)]
fn decode_credit(size: usize) -> Result<()> {
    let mut message = [0; 80];
    match diag_k::at_decode_credit(size as u64, &mut message) {
        Ok(1) => Ok(()),
        Ok(n) if (2..=80).contains(&n) => Err(Failure::Internal(
            String::from_utf8(message[..n as usize].to_vec()).unwrap(),
        )),
        _ => Err(Failure::Internal("invalid decode credit".into())),
    }
}

pub fn diag_qualification(raw: &[u8], status: Option<&str>) -> Result<serde_json::Value> {
    let mut cap = raw.len().max(128);
    loop {
        decode_credit(cap)?;
        let mut doc = vec![0; cap];
        let mut error = vec![0; cap];
        let n = diag_k::at_qualification_decode(
            raw,
            &mut doc,
            &mut vec![0; cap],
            &mut vec![0; 4 * cap + 4],
            &mut error,
        )
        .unwrap();
        if n < 0 {
            error.truncate((-n) as usize);
            return Err(String::from_utf8(error).unwrap().into());
        }
        if n == 0 {
            let next = diag_k::at_decode_grow(cap as u64).unwrap() as usize;
            assert!(next > cap, "K did not grow the decoder scratch");
            cap = next;
            continue;
        }
        doc.truncate(n as usize);
        let mut args = vec![b'['];
        args.extend(doc);
        args.push(b',');
        let mut w = Loan::default();
        w.option(status.as_ref(), |w, s| w.string(s));
        args.extend(w.encode());
        args.push(b']');
        decode_credit(args.len())?;
        return Ok(project(&diag_bytes(52, &args)));
    }
}
