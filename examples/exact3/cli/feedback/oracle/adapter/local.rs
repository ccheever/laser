fn local_label(cohort: bool, value: Option<&str>) -> Option<String> {
    let bytes = value.unwrap_or_default().as_bytes();
    let mut d = vec![0; bytes.len()];
    let n = k::xcli_local_label(cohort, value.is_some(), bytes, &mut d).unwrap();
    if n == -2 {
        return None;
    }
    d.truncate(n.try_into().unwrap());
    Some(String::from_utf8(d).unwrap())
}
fn staged_name(sid: Option<&str>) -> Result<String, String> {
    let s = sid.unwrap_or_default().as_bytes();
    let mut d = vec![0; s.len() + 64];
    let n = k::xcli_staged_filename(sid.is_some(), s, &mut d).unwrap();
    assert_ne!(n, 0);
    d.truncate(n.unsigned_abs() as usize);
    let name = String::from_utf8(d).unwrap();
    if n < 0 {
        Err(name)
    } else {
        Ok(name)
    }
}
fn staged_file(staged: &StagedEnvelope) -> Vec<u8> {
    let payload = serde_json::to_vec(&staged.payload).unwrap();
    let mut tape = vec![0; payload.len()];
    let mut size = payload.len() * 2 + 256;
    loop {
        let mut tmp = vec![0; size];
        let mut d = vec![0; size];
        let n = k::xcli_stage_file(
            &payload,
            staged.payload_sha256.as_bytes(),
            staged.secret_matches as u64,
            staged.high_entropy_hits as u64,
            &mut tmp,
            &mut tape,
            &mut d,
        )
        .unwrap();
        if n == -1 {
            size *= 2;
            continue;
        }
        d.truncate(n.try_into().unwrap());
        return d;
    }
}
fn write_staged_in(cwd: &Path, subdir: &str, staged: &StagedEnvelope) -> Result<PathBuf, String> {
    let path = feedback_root(cwd)
        .join(subdir)
        .join(staged_name(staged.payload["sessionId"].as_str())?);
    write_atomic(&path, &staged_file(staged))?;
    Ok(path)
}
fn audit_display(eval: &AuditEvaluation) -> (String, String, String) {
    let mut g = vec![];
    for r in &eval.receipts {
        g.push(u8::from(r.explained) | (u8::from(r.acked) << 1));
        for s in [&r.id, &r.description] {
            g.extend_from_slice(&(s.len() as u32).to_le_bytes());
            g.extend_from_slice(s.as_bytes())
        }
    }
    let s = &eval.summary;
    let counts = [
        s.workaround_count,
        s.need_count,
        s.win_count,
        s.explained_receipts,
        s.acked_receipts,
        s.unexplained_receipts,
    ]
    .map(|v| v as u64);
    let id = &eval.meta.session_id;
    let mut d = vec![0; g.len() + 24 * eval.receipts.len() + id.len() + crate::VERSION.len() + 384];
    let mut notice = [0; 160];
    let mut sizes = [0; 2];
    let n = k::xcli_audit_display(
        id.as_bytes(),
        crate::VERSION.as_bytes(),
        &g,
        &counts,
        &mut d,
        &mut notice,
        &mut sizes,
    )
    .unwrap();
    d.truncate(n.try_into().unwrap());
    let a = sizes[0] as usize;
    let b = sizes[1] as usize;
    (
        String::from_utf8(d).unwrap(),
        std::str::from_utf8(&notice[..a]).unwrap().to_owned(),
        std::str::from_utf8(&notice[a..b]).unwrap().to_owned(),
    )
}
fn audit_outcome(eval: &AuditEvaluation) -> Outcome {
    let (text, message, title) = audit_display(eval);
    let mut out = Outcome::new(
        json!({"action":"audit","ok":message.is_empty(),"data":{"sessionId":eval.meta.session_id,"summary":eval.summary,"receipts":eval.receipts}}),
        text,
    );
    if !message.is_empty() {
        out.findings.push(
            Diagnostic::new(ids::FEEDBACK_AUDIT_INCOMPLETE, message).fix(Fix::command(
                title,
                Applicability::None,
                ["exact", "feedback", "audit"],
            )),
        );
    }
    out
}
fn local_action(action: u32, cwd: &Path, request: Option<&Request>) -> Outcome {
    let mut st = [0; 2];
    let mut op = 0;
    let mut ok = true;
    let mut disabled = false;
    let mut label = None;
    let mut meta = None;
    let mut evaluation = None;
    let mut staged = None;
    let mut path = None;
    let mut error = String::new();
    loop {
        op = k::xcli_feedback_step(action, op, ok, disabled, &mut st).unwrap();
        ok = match op {
            1 => {
                let c = effective_consent(cwd);
                disabled = c.mode == ConsentMode::Never;
                label = c.cohort_project_id;
                true
            }
            2 => {
                let selected =
                    local_label(false, request.unwrap().string("label")).or(label.take());
                begin_session(cwd, selected)
                    .map(|v| meta = Some(v))
                    .map_err(|e| error = e)
                    .is_ok()
            }
            3 => resolve_or_create_active_session(cwd, label.take())
                .map(|v| meta = Some(v))
                .map_err(|e| error = e)
                .is_ok(),
            4 => {
                evaluation = Some(evaluate_session_audit(cwd, meta.as_ref().unwrap()));
                true
            }
            5 => {
                let r = request.unwrap();
                build_staged(
                    cwd,
                    evaluation.as_ref().unwrap(),
                    r.flag("surface"),
                    r.string("repro-url"),
                    r.string("agent"),
                )
                .map(|v| staged = Some(v))
                .map_err(|e| error = e)
                .is_ok()
            }
            6 => write_staged_in(cwd, "staged", staged.as_ref().unwrap())
                .map(|v| path = Some(v))
                .map_err(|e| error = e)
                .is_ok(),
            7 => seal_session(cwd, &mut evaluation.as_mut().unwrap().meta).is_ok(),
            8 => {
                path = Some(feedback_root(cwd));
                path.as_ref().unwrap().exists()
            }
            9 => fs::remove_dir_all(path.as_ref().unwrap())
                .map_err(|e| error = format!("clear feedback dir: {e}"))
                .is_ok(),
            10 => {
                return match action {
                    2 | 7 => Outcome::new(
                        json!({"action":if action==2{"begin"}else{"audit"},"ok":true,"data":{"disabled":true}}),
                        "feedback is disabled (\x60never\x60).",
                    ),
                    9 => Outcome::new(json!({"action":"stage","ok":true,"data":{}}), "disabled"),
                    _ => panic!("unexpected disabled action"),
                }
            }
            11 => break,
            12 => return malformed(error),
            _ => panic!("unexpected local action"),
        };
    }
    match action {
        2 => {
            let id = meta.unwrap().session_id;
            Outcome::new(
                json!({"action":"begin","ok":true,"data":{"sessionId":id}}),
                format!("Started feedback session {id}"),
            )
        }
        7 => audit_outcome(&evaluation.unwrap()),
        8 => {
            let payload = staged.unwrap().payload;
            let text = stage_pretty(&serde_json::to_vec(&payload).unwrap());
            Outcome::new(json!({"action":"preview","ok":true,"data":payload}), text)
        }
        9 => {
            let id = evaluation.unwrap().meta.session_id;
            let name = path.unwrap().display().to_string();
            Outcome::new(
                json!({"action":"stage","ok":true,"data":{"sessionId":id,"path":name,"sha256":staged.unwrap().payload_sha256}}),
                format!("Staged session {id} at {name}"),
            )
        }
        20 => Outcome::new(
            json!({"action":"clear","ok":true,"data":{"cleared":true}}),
            format!(
                "Cleared local feedback state under {}",
                path.unwrap().display()
            ),
        ),
        _ => unreachable!(),
    }
}
fn act_begin(cwd: &Path, r: &Request) -> Outcome {
    local_action(2, cwd, Some(r))
}
fn act_audit(cwd: &Path) -> Outcome {
    local_action(7, cwd, None)
}
fn act_preview(cwd: &Path, r: &Request) -> Outcome {
    local_action(8, cwd, Some(r))
}
fn act_stage(cwd: &Path, r: &Request) -> Outcome {
    local_action(9, cwd, Some(r))
}
fn act_clear(cwd: &Path) -> Outcome {
    local_action(20, cwd, None)
}
