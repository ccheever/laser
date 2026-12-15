fn from_artifact(v: &serde_json::Value) -> Artifact {
    Artifact {
        path: v["path"].as_str().unwrap().into(),
        revision: v["revision"].as_str().unwrap().into(),
        bytes: v["bytes"].as_u64().unwrap(),
    }
}
pub fn qualification_outcome(evidence: serde_json::Value, artifacts: Vec<Artifact>) -> Outcome {
    let (result, text, findings, _, files): (
        serde_json::Value,
        String,
        Vec<exact_diag::Diagnostic>,
        (),
        Vec<serde_json::Value>,
    ) = {
        let (r, s, f, _n, a): (_, _, _, Vec<serde_json::Value>, _) =
            diag_call(21, serde_json::to_vec(&(evidence, artifacts)).unwrap());
        (r, s, f, (), a)
    };
    Outcome {
        result,
        text,
        findings,
        next: vec![],
        artifacts: files.iter().map(from_artifact).collect(),
    }
}

pub fn envelope(verb: &str, started: Instant, result: Result<Outcome>) -> Envelope {
    envelope_of(
        verb,
        DiagEffects::once(5, 24, || std::env::args().collect()),
        started,
        result,
    )
}
pub fn envelope_of(
    verb: &str,
    argv: Vec<String>,
    started: Instant,
    result: Result<Outcome>,
) -> Envelope {
    use exact_op::{Next, Verdict};
    let (wire, text) = diag_envelope(verb, argv, started, result);
    let mut v: serde_json::Value = serde_json::from_slice(&wire).unwrap();
    let r = &v["receipt"];
    let receipt = Receipt {
        tool: r["tool"].as_str().unwrap().into(),
        version: r["version"].as_str().unwrap().into(),
        argv: serde_json::from_value(r["argv"].clone()).unwrap(),
        input: r["input"].clone(),
        elapsed_ms: r["elapsed_ms"].as_u64().unwrap(),
    };
    Envelope {
        envelope: v["envelope"].as_u64().unwrap() as u32,
        verb: serde_json::from_value(v["verb"].take()).unwrap(),
        verdict: match v["verdict"].as_str().unwrap() {
            "pass" => Verdict::Pass,
            "findings" => Verdict::Findings,
            "usage" => Verdict::Usage,
            "environment" => Verdict::Environment,
            "internal" => Verdict::Internal,
            _ => unreachable!(),
        },
        exit_code: v["exit_code"].as_i64().unwrap() as i32,
        result: v["result"].take(),
        findings: serde_json::from_value(v["findings"].take()).unwrap(),
        next: v["next"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| Next {
                argv: serde_json::from_value(n["argv"].clone()).unwrap(),
                why: n["why"].as_str().unwrap().into(),
                applicability: serde_json::from_value(n["applicability"].clone()).unwrap(),
            })
            .collect(),
        artifacts: v["artifacts"]
            .as_array()
            .unwrap()
            .iter()
            .map(from_artifact)
            .collect(),
        receipt,
        text,
    }
}

#[doc(hidden)]
pub fn diag_envelope(
    verb: &str,
    argv: Vec<String>,
    started: Instant,
    result: Result<Outcome>,
) -> (Vec<u8>, String) {
    let o = result.unwrap_or_else(|e| e.outcome_of(argv.clone()));
    let receipt = (
        &argv,
        env!("CARGO_PKG_VERSION"),
        DiagEffects::once(4, 25, || started.elapsed().as_millis() as u64),
    );
    let bytes = serde_json::to_vec(&(
        verb,
        o.result,
        &o.text,
        o.findings,
        o.next,
        o.artifacts,
        receipt,
    ))
    .unwrap();
    (diag_bytes(22, &bytes), o.text)
}
