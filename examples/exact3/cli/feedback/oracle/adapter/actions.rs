use crate::bridge::library as k;

pub fn run(request: &Request) -> Outcome {
    let cwd = &request.cwd;
    let action = request.target.as_deref();
    let s = action.unwrap_or_default();
    let mut message = Vec::new();
    let mut id = k::xcli_feedback(action.is_some(), s.as_bytes(), false, &mut message).unwrap();
    if id == 15 {
        id = k::xcli_feedback(
            true,
            s.as_bytes(),
            request.flag("include-surface"),
            &mut message,
        )
        .unwrap();
    } else if id == 0 {
        message.resize(s.len() + 256, 0);
        id = k::xcli_feedback(action.is_some(), s.as_bytes(), false, &mut message).unwrap();
    }
    match id {
        1 => act_status(cwd),
        2 => act_begin(cwd, request),
        3 => act_note(cwd, request),
        4 => act_need(cwd, request),
        5 => act_checkpoint(cwd, request),
        6 => act_ack(cwd, request),
        7 => act_audit(cwd),
        8 => act_preview(cwd, request),
        9 => act_stage(cwd, request),
        10 => act_send(cwd, request),
        11 => act_delete(cwd, request),
        12 => act_set_mode(cwd, ConsentMode::Ask, false),
        13 => act_set_mode(cwd, ConsentMode::Local, false),
        14 => act_set_mode(cwd, ConsentMode::Never, false),
        15 | 21 => act_set_mode(cwd, ConsentMode::Always, id == 21),
        16 | 17 => act_source_disclosure(id == 16),
        18 => act_cohort(cwd, request),
        19 => act_reset_id(),
        20 => act_clear(cwd),
        _ => {
            assert!(id < 0);
            message.truncate((-id) as usize);
            malformed(String::from_utf8(message).unwrap())
        }
    }
}

fn codes(envelope: &Envelope) -> Vec<String> {
    let mut g = Vec::new();
    for f in &envelope.findings {
        g.extend_from_slice(&(f.id.len() as u32).to_le_bytes());
        g.extend_from_slice(f.id.as_bytes());
    }
    let mut d = vec![0; g.len().max(11)];
    let n = k::xcli_exit_codes(envelope.exit_code != 0, &g, &mut d).unwrap();
    let mut rest = &d[..n as usize];
    let mut values = vec![];
    while !rest.is_empty() {
        let size = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        values.push(std::str::from_utf8(&rest[4..4 + size]).unwrap().to_owned());
        rest = &rest[4 + size..];
    }
    values
}

pub(crate) fn record_cli_exit(cwd: &Path, verb: &str, host: Option<&str>, envelope: &Envelope) {
    let mut st = [0];
    let mut op = k::xcli_record_cli_exit(0, false, verb.as_bytes(), &mut st).unwrap();
    let mut cohort = None;
    let mut id = String::new();
    loop {
        let reply = match op {
            1 => {
                let c = effective_consent(cwd);
                cohort = c.cohort_project_id;
                c.mode == ConsentMode::Never
            }
            2 => is_globally_disabled(),
            3 => cwd.join(".exact3").is_dir(),
            4 => env::var("EXACT3_FEEDBACK_SESSION").is_ok(),
            5 => resolve_or_create_active_session(cwd, cohort.take())
                .map(|m| id = m.session_id)
                .is_ok(),
            6 => append_cli_telemetry(
                cwd,
                &id,
                CliTelemetryLine {
                    id: String::new(),
                    ts: now_rfc3339(),
                    epoch: now_epoch_secs(),
                    source: "cli".to_owned(),
                    component: "exact3".to_owned(),
                    verb: verb.to_owned(),
                    target: host.map(str::to_owned),
                    exit: envelope.exit_code,
                    ms: envelope.receipt.elapsed_ms,
                    error_codes: codes(envelope),
                },
            )
            .is_ok(),
            7 => return,
            _ => panic!("invalid exit operation"),
        };
        op = k::xcli_record_cli_exit(op, reply, &[], &mut st).unwrap();
    }
}
