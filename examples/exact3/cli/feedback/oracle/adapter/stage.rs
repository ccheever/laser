fn stage_word(id: u32) -> String {
    let mut d = [0; 64];
    let n = k::xcli_stage_word(id, &mut d).unwrap();
    String::from_utf8(d[..n as usize].to_vec()).unwrap()
}
fn stage_rows<T: session::FileRecord>(rows: &[T]) -> Vec<u8> {
    let mut d = vec![b'['];
    for (i, row) in rows.iter().enumerate() {
        if i != 0 {
            d.push(b',')
        }
        row.emit(&mut d)
    }
    d.push(b']');
    d
}
fn stage_put(g: &mut Vec<u8>, idx: usize, b: &[u8]) {
    let p = g.len() as u32;
    g[4 * idx..4 * idx + 4].copy_from_slice(&p.to_le_bytes());
    g.extend_from_slice(&(b.len() as u32).to_le_bytes());
    g.extend_from_slice(b)
}
fn stage_input(
    eval: &AuditEvaluation,
    cohort: Option<&str>,
    end: &str,
    workspace: &str,
    agent: &str,
    url: Option<&str>,
    surface: Option<&Exact3SurfaceSummary>,
) -> Vec<u8> {
    let mut g = vec![0; 64];
    let platform = format!("{} {}", env::consts::OS, env::consts::ARCH);
    let m = &eval.meta;
    for (idx, word) in [
        Some(crate::VERSION),
        m.run_id.as_deref(),
        Some(&m.session_id),
        Some(&m.started_at),
        Some(end),
        m.cohort_project_id.as_deref(),
        cohort,
        Some(workspace),
        Some(agent),
        Some(&platform),
    ]
    .into_iter()
    .enumerate()
    {
        if let Some(v) = word {
            stage_put(&mut g, idx, v.as_bytes())
        }
    }
    stage_put(&mut g, 10, &serde_json::to_vec(&eval.summary).unwrap());
    stage_put(&mut g, 11, &stage_rows(&eval.notes));
    stage_put(&mut g, 12, &stage_rows(&eval.acks));
    stage_put(
        &mut g,
        13,
        &serde_json::to_vec(&eval.telemetry_events).unwrap(),
    );
    if let Some(v) = url {
        stage_put(&mut g, 14, v.as_bytes())
    }
    if let Some(v) = surface {
        stage_put(&mut g, 15, &serde_json::to_vec(v).unwrap())
    }
    g
}
fn stage_scan(eval: &AuditEvaluation) -> [u64; 2] {
    let mut totals = [0; 2];
    let mut tmp = vec![];
    let mut d = vec![];
    let mut scan = |note: bool, text: &str, m: usize, h: usize| {
        let mut n = text.len() + 32;
        loop {
            tmp.resize(n, 0);
            d.resize(n, 0);
            let status = k::xcli_stage_scan(
                note,
                text.as_bytes(),
                m as u64,
                h as u64,
                &mut tmp,
                &mut d,
                &mut totals,
            )
            .unwrap();
            if status == -1 {
                n *= 2;
                continue;
            }
            assert_eq!(status, 0);
            break;
        }
    };
    for v in &eval.notes {
        scan(true, &v.summary, v.secret_matches, v.high_entropy_hits)
    }
    for v in &eval.acks {
        scan(false, "", v.secret_matches, v.high_entropy_hits)
    }
    totals
}
fn stage_agent(op: u32, available: bool, value: &str, agent: &mut String) -> bool {
    let mut bytes = vec![0; value.len() + 7];
    let n = k::xcli_stage_agent(op, available, value.as_bytes(), &mut bytes).unwrap();
    assert!(n >= 0);
    if n > 0 {
        bytes.truncate(n as usize - 1);
        *agent = String::from_utf8(bytes).unwrap()
    }
    n > 0
}
fn stage_content(g: &[u8], counts: &[u64], products: u32, ephemeral: bool) -> (Vec<u8>, String) {
    let mut size = g.len() + 512;
    loop {
        let mut scratch = vec![0; size];
        let mut tape = vec![0; size];
        let mut data = vec![0; size];
        let mut hash = [0; 64];
        let n = k::xcli_stage_payload(
            g,
            counts,
            products,
            ephemeral,
            &mut scratch,
            &mut tape,
            &mut data,
            &mut hash,
        )
        .unwrap();
        if n == -1 {
            size *= 2;
            continue;
        }
        data.truncate(n.try_into().unwrap());
        return (data, String::from_utf8(hash.to_vec()).unwrap());
    }
}
fn stage_pretty(input: &[u8]) -> String {
    let mut tape = vec![0; input.len()];
    let mut d = vec![0; input.len() * 2 + 32];
    loop {
        let n = k::xcli_stage_pretty(input, &mut tape, &mut d).unwrap();
        if n == -1 {
            d.resize(d.len() * 2, 0);
            continue;
        }
        d.truncate(n.try_into().unwrap());
        return String::from_utf8(d).unwrap();
    }
}
fn build_staged(
    cwd: &Path,
    eval: &AuditEvaluation,
    include_surface: bool,
    repro_url_raw: Option<&str>,
    explicit_agent: Option<&str>,
) -> Result<StagedEnvelope, String> {
    let mut st = [0; 2];
    let mut op = 0;
    let mut ok = true;
    let mut url = None;
    let mut surface = None;
    let mut totals = [0; 2];
    let mut agent = String::new();
    let mut cohort = None;
    let mut end = eval.meta.ended_at.clone();
    let mut workspace = String::new();
    let mut ephemeral = false;
    let mut error = String::new();
    loop {
        op = k::xcli_stage_step(
            op,
            ok,
            include_surface,
            eval.meta.ended_at.is_some(),
            &mut st,
        )
        .unwrap();
        ok = match op {
            1 => match repro_url_raw {
                Some(s) => {
                    url = sanitize_repro_url(s);
                    url.is_some()
                }
                None => true,
            },
            2 => match compute_exact3_surface_summary(cwd) {
                Ok(s) => {
                    surface = Some(s);
                    true
                }
                Err(e) => {
                    error = e;
                    false
                }
            },
            3 => {
                totals = stage_scan(eval);
                true
            }
            4 => stage_agent(
                op,
                explicit_agent.is_some(),
                explicit_agent.unwrap_or_default(),
                &mut agent,
            ),
            5 => {
                let s = env::var(stage_word(op)).ok();
                stage_agent(
                    op,
                    s.is_some(),
                    s.as_deref().unwrap_or_default(),
                    &mut agent,
                )
            }
            6 => stage_agent(op, std::io::stdin().is_terminal(), "", &mut agent),
            7 => {
                cohort = effective_consent(cwd).cohort_project_id;
                true
            }
            8 => {
                end = Some(format_utc_rfc3339(now_epoch_secs()));
                true
            }
            9 => {
                workspace = compute_workspace_id(cwd);
                ephemeral = is_ephemeral_env();
                true
            }
            10 | 11 => cwd.join(stage_word(op)).exists(),
            12 | 13 => cwd.join(stage_word(op)).is_dir(),
            14 => {
                let g = stage_input(
                    eval,
                    cohort.as_deref(),
                    end.as_deref().unwrap(),
                    &workspace,
                    &agent,
                    url.as_deref(),
                    surface.as_ref(),
                );
                let counts = [
                    eval.cli_commands as u64,
                    eval.cli_failures as u64,
                    eval.uncoded_cli_failures as u64,
                ];
                let (data, payload_sha256) = stage_content(&g, &counts, st[1], ephemeral);
                return Ok(StagedEnvelope {
                    payload: serde_json::from_slice(&data).unwrap(),
                    secret_matches: totals[0] as usize,
                    high_entropy_hits: totals[1] as usize,
                    payload_sha256,
                });
            }
            15 => return Err(stage_word(op)),
            16 => return Err(error),
            _ => panic!("invalid stage request"),
        };
    }
}
