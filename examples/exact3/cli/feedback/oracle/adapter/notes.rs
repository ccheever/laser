fn note_input(request: &Request) -> Vec<u8> {
    let mut g = vec![0; 56];
    for (i, key) in [
        "kind",
        "summary",
        "capability",
        "status",
        "area",
        "receipt",
        "reason",
        "expected",
        "observed",
        "workaround",
        "detail",
        "code",
        "seam",
        "for",
    ]
    .into_iter()
    .enumerate()
    {
        if let Some(Some(exact_op::Arg::String(s))) = request.args.get(key) {
            let p = g.len() as u32;
            g[i * 4..i * 4 + 4].copy_from_slice(&p.to_le_bytes());
            g.extend_from_slice(&(s.len() as u32).to_le_bytes());
            g.extend_from_slice(s.as_bytes());
        }
    }
    g
}
fn act_note(cwd: &Path, r: &Request) -> Outcome {
    author(cwd, r, 3, "note")
}
fn act_need(cwd: &Path, r: &Request) -> Outcome {
    author(cwd, r, 4, "need")
}
fn act_checkpoint(cwd: &Path, r: &Request) -> Outcome {
    author(cwd, r, 5, "checkpoint")
}
fn act_ack(cwd: &Path, r: &Request) -> Outcome {
    author(cwd, r, 6, "ack")
}

fn author(cwd: &Path, r: &Request, action: u32, label: &str) -> Outcome {
    let consent = effective_consent(cwd);
    let g = note_input(r);
    let mut raw = vec![0; g.len() + 192];
    let n = k::xcli_note_plan(action, consent.mode == ConsentMode::Never, &g, &mut raw).unwrap();
    if n == -1 {
        return Outcome::new(json!({"action":label,"ok":true,"data":{}}), "disabled");
    }
    if n < -1 {
        raw.truncate((-n - 2) as usize);
        return malformed(String::from_utf8(raw).unwrap());
    }
    assert!(n > 0);
    raw.truncate((n - 1) as usize);
    let meta = match resolve_or_create_active_session(cwd, consent.cohort_project_id) {
        Ok(m) => m,
        Err(e) => return malformed(e),
    };
    let cost = match r.args.get("cost-min") {
        Some(Some(exact_op::Arg::Integer(n))) => *n,
        _ => -1,
    };
    let mut st = [0; 16];
    let mut cap = raw.len() + g.len() + 64;
    let d = loop {
        let mut d = vec![0; cap];
        let mut tmp = vec![0; cap];
        let size = k::xcli_note(action, &g, &raw, cost, &mut tmp, &mut d, &mut st).unwrap();
        if size == -1 {
            cap = cap.checked_mul(2).unwrap();
            continue;
        }
        assert!(size >= 0);
        break d;
    };
    let mut p = 0;
    let mut field = |n: u32| -> Option<String> {
        if n == u32::MAX {
            return None;
        }
        let a = p;
        p += n as usize;
        Some(std::str::from_utf8(&d[a..p]).unwrap().to_owned())
    };
    let text = field(st[2]).unwrap();
    let get = |at: u32| -> Option<String> {
        if at == 0 {
            return None;
        }
        if at == u32::MAX {
            return Some("milestone".to_owned());
        }
        let a = at as usize;
        let n = u32::from_le_bytes(g[a..a + 4].try_into().unwrap()) as usize;
        Some(
            std::str::from_utf8(&g[a + 4..a + 4 + n])
                .unwrap()
                .to_owned(),
        )
    };
    let secret_matches = st[0] as usize;
    let high_entropy_hits = st[1] as usize;
    if action == 6 {
        let receipt_id = r.string("receipt").unwrap();
        let ack = ReceiptAck {
            ts: now_rfc3339(),
            receipt_id: receipt_id.to_owned(),
            reason: text,
            secret_matches,
            high_entropy_hits,
        };
        return match append_ack(cwd, &meta.session_id, &ack) {
            Ok(()) => Outcome::new(
                json!({"action":label,"ok":true,"data":{"receiptId":receipt_id}}),
                format!("Acknowledged receipt \x60{receipt_id}\x60."),
            ),
            Err(e) => malformed(e),
        };
    }
    let detail = (st[15] != 0).then(|| NoteDetail {
        expected: field(st[3]),
        observed: field(st[4]),
        workaround: field(st[5]),
        detail: field(st[6]),
    });
    let note = FeedbackNote {
        id: String::new(),
        ts: now_rfc3339(),
        component: "exact3".to_owned(),
        kind: if action == 3 {
            r.string("kind").unwrap()
        } else {
            label
        }
        .to_owned(),
        area: get(st[7]),
        capability: get(st[8]),
        status: get(st[9]),
        error_code: get(st[10]),
        seam: get(st[11]),
        receipt_ref: get(st[12]),
        cost_min: (st[14] != 0).then_some(st[13]),
        summary: text,
        detail,
        secret_matches,
        high_entropy_hits,
    };
    match append_note(cwd, &meta.session_id, note) {
        Ok(saved) => {
            let mut data = json!({"id":saved.id});
            if action != 5 {
                data["sessionId"] = json!(meta.session_id)
            }
            Outcome::new(
                json!({"action":label,"ok":true,"data":data}),
                format!(
                    "Recorded {} [{}] in session {}",
                    saved.kind, saved.id, meta.session_id
                ),
            )
        }
        Err(e) => malformed(e),
    }
}
