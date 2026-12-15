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
        &root().join("apps/hello/app.contract"),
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
    build::build_preparing(options, source, prebuild)
        .and_then(|p| build::outcome(&p))
        .unwrap_or_else(Failure::outcome)
}
pub fn test_request(request: &Request) -> Outcome {
    let v: serde_json::Value = diag_call(
        51,
        serde_json::to_vec(&(request.host, &request.target)).unwrap(),
    );
    if v[0] != "qualify" {
        return diag_usage(&v).outcome();
    }
    qualify().unwrap_or_else(Failure::outcome)
}
pub fn qualify() -> Result<Outcome> {
    let path = root().join("target/skelios/qualification-envelope.json");
    if path.exists() {
        fs::remove_file(&path).map_err(|e| e.to_string())?
    }
    let suite: Vec<String> = diag_call(20, b"[0]".to_vec());
    let output = tool_command(&suite[0])
        .args(&suite[1..])
        .current_dir(root())
        .output()
        .map_err(|e| {
            Failure::environment(format!(
                "cannot start cargo: {e}; install the pinned toolchain"
            ))
        })?;
    let data = fs::read(path).map_err(|e| {
        format!(
            "qualification wrote no envelope: {e}; {}",
            lossy(&output.stderr)
        )
    })?;
    let value: serde_json::Value = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
    let status = (!output.status.success()).then(|| output.status.to_string());
    let mut v: serde_json::Value = diag_call(52, serde_json::to_vec(&(&value, status)).unwrap());
    let findings: Vec<exact_diag::Diagnostic> =
        serde_json::from_value(value["findings"].clone()).map_err(|e| e.to_string())?;
    let mut artifacts = Vec::new();
    for path in v[1].as_array().unwrap() {
        artifacts.push(artifact(
            &root().join(path.as_str().ok_or("artifact path missing")?),
        )?);
    }
    if let Some(message) = v[2].as_str() {
        return Err(message.into());
    }
    Ok(Outcome {
        result: v[3].take(),
        text: v[4].as_str().unwrap().into(),
        findings,
        artifacts,
        next: Vec::new(),
    })
}
