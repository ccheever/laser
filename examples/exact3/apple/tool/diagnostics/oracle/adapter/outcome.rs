fn from_artifact(v: &serde_json::Value) -> Artifact {
    Artifact {
        path: v["path"].as_str().unwrap().into(),
        revision: v["revision"].as_str().unwrap().into(),
        bytes: v["bytes"].as_u64().unwrap(),
    }
}
pub fn qualification_outcome(evidence: serde_json::Value, artifacts: Vec<Artifact>) -> Outcome {
    let mut w = Loan::tuple(2);
    w.value(&evidence);
    w.array(&artifacts, Loan::artifact);
    let mut reply = w.call(21);
    Outcome {
        result: reply[0].take(),
        text: word(&reply[1]),
        findings: list(&reply[2], finding),
        next: vec![],
        artifacts: list(&reply[4], from_artifact),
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
    let mut v = project(&wire);
    let r = &v["receipt"];
    let receipt = Receipt {
        tool: r["tool"].as_str().unwrap().into(),
        version: r["version"].as_str().unwrap().into(),
        argv: list(&r["argv"], word),
        input: r["input"].clone(),
        elapsed_ms: r["elapsed_ms"].as_u64().unwrap(),
    };
    Envelope {
        envelope: v["envelope"].as_u64().unwrap() as u32,
        verb: optional(&v["verb"], word),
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
        findings: list(&v["findings"], finding),
        next: v["next"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| Next {
                argv: list(&n["argv"], word),
                why: n["why"].as_str().unwrap().into(),
                applicability: applicability(&n["applicability"]),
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
    let elapsed = DiagEffects::once(4, 25, || started.elapsed().as_millis() as u64);
    let w = envelope_loan(verb, &o, &argv, elapsed);
    // The tuple reader of mode 22 takes four u32 tape cells per byte, so
    // K refuses an envelope whose text or tuple exceeds its limit.
    let wire = match text_credit(w.text.len()) {
        Some(refusal) => Err(refusal),
        None => {
            let wire = w.encode();
            text_credit(wire.len()).map_or(Ok(wire), Err)
        }
    };
    match wire {
        Ok(wire) => (diag_bytes(22, &wire), o.text),
        Err(refusal) => {
            let o = Failure::Internal(refusal).outcome_of(argv.clone());
            let wire = envelope_loan(verb, &o, &argv, elapsed).encode();
            (diag_bytes(22, &wire), o.text)
        }
    }
}

fn envelope_loan(verb: &str, o: &Outcome, argv: &[String], elapsed: u64) -> Loan {
    let mut w = Loan::tuple(7);
    w.string(verb);
    w.value(&o.result);
    w.string(&o.text);
    w.array(&o.findings, Loan::finding);
    w.array(&o.next, Loan::next);
    w.array(&o.artifacts, Loan::artifact);
    w.row(6, 3);
    w.strings(argv);
    w.string(env!("CARGO_PKG_VERSION"));
    w.row(2, elapsed);
    w
}
