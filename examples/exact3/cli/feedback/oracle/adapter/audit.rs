fn audit_text(id: u32) -> String {
    let mut b = [0; 32];
    let n = k::xcli_audit_word(id, &mut b).unwrap();
    std::str::from_utf8(&b[..n as usize]).unwrap().to_owned()
}

fn record(g: &mut [u8], pos: usize, value: usize) {
    g[pos..pos + 4].copy_from_slice(&u32::try_from(value).unwrap().to_le_bytes())
}
fn loan(g: &mut Vec<u8>, pos: usize, s: &str) {
    let start = g.len();
    record(g, pos, start);
    g.extend_from_slice(&(s.len() as u32).to_le_bytes());
    g.extend_from_slice(s.as_bytes());
}
pub fn audit_tape(
    lines: &[CliTelemetryLine],
    notes: &[FeedbackNote],
    acks: &[ReceiptAck],
    changed: usize,
) -> Vec<u8> {
    let start = 16 + 32 * lines.len();
    let ack = start + 8 * notes.len();
    let mut g = vec![0; ack + 4 * acks.len()];
    for (i, n) in [lines.len(), notes.len(), acks.len(), changed]
        .into_iter()
        .enumerate()
    {
        record(&mut g, i * 4, n)
    }
    for (i, line) in lines.iter().enumerate() {
        let b = 16 + i * 32;
        loan(&mut g, b, &line.id);
        loan(&mut g, b + 4, &line.verb);
        if let Some(t) = &line.target {
            loan(&mut g, b + 8, t)
        }
        g[b + 12..b + 16].copy_from_slice(&line.exit.to_le_bytes());
        g[b + 16..b + 24].copy_from_slice(&line.epoch.to_le_bytes());
        let at = g.len();
        record(&mut g, b + 24, at);
        record(&mut g, b + 28, line.error_codes.len());
        g.resize(at + 4 * line.error_codes.len(), 0);
        for (j, c) in line.error_codes.iter().enumerate() {
            loan(&mut g, at + 4 * j, c)
        }
    }
    for (i, n) in notes.iter().enumerate() {
        loan(&mut g, start + 8 * i, &n.kind);
        if let Some(id) = &n.receipt_ref {
            loan(&mut g, start + 8 * i + 4, id)
        }
    }
    for (i, a) in acks.iter().enumerate() {
        loan(&mut g, ack + i * 4, &a.receipt_id)
    }
    g
}
pub fn evaluate_session_audit(project_dir: &Path, meta: &SessionMeta) -> AuditEvaluation {
    let dir = session_dir(project_dir, &meta.session_id);
    let lines = read_jsonl::<CliTelemetryLine>(&dir.join("telemetry.jsonl"));
    let notes = read_jsonl::<FeedbackNote>(&dir.join("notes.jsonl"));
    let acks = read_jsonl::<ReceiptAck>(&dir.join("acks.jsonl"));
    let changed = local_git_changed_file_count(project_dir, meta.base_git_head.as_deref());
    summarize(meta, lines, notes, acks, changed)
}
pub fn summarize(
    meta: &SessionMeta,
    lines: Vec<CliTelemetryLine>,
    notes: Vec<FeedbackNote>,
    acks: Vec<ReceiptAck>,
    changed: usize,
) -> AuditEvaluation {
    let g = audit_tape(&lines, &notes, &acks, changed);
    let mut tmp = vec![0; lines.len() + g.len() / 4];
    let mut rows = vec![0; 23 + lines.len() * 11];
    let mut text = vec![0; g.len() + 192 * (lines.len() + 1)];
    let size = k::xcli_audit(&g, &mut tmp, &mut rows, &mut text).unwrap();
    assert!(size >= 0);
    let mut receipts = vec![];
    let mut telemetry_events = vec![];
    for row in rows[12..].chunks_exact(11).take(rows[0] as usize) {
        let line = lines.get(row[0] as usize);
        receipts.push(BlockingReceipt {
            id: line.map_or_else(|| audit_text(6), |l| l.id.clone()),
            kind: audit_text(row[1]),
            description: std::str::from_utf8(&text[row[8] as usize..row[9] as usize])
                .unwrap()
                .to_owned(),
            explained: row[6] != 0,
            acked: row[7] != 0,
        });
        if let Some(l) = line {
            let pos = row[5] as usize;
            telemetry_events.push(TelemetryEventExport {
                component: audit_text(4),
                source: audit_text(5),
                event_type: audit_text(row[10]),
                verb: Some(l.verb.clone()),
                target: l.target.clone(),
                code_or_topic: (pos != 0).then(|| {
                    let n = u32::from_le_bytes(g[pos..pos + 4].try_into().unwrap()) as usize;
                    std::str::from_utf8(&g[pos + 4..pos + 4 + n])
                        .unwrap()
                        .to_owned()
                }),
                count: row[2] as u64,
                span_ms: (row[10] == 1).then_some(row[3] as u64 | ((row[4] as u64) << 32)),
                recovered: Some(row[1] == 1),
            });
        }
    }
    AuditEvaluation {
        meta: meta.clone(),
        notes,
        acks,
        receipts,
        telemetry_events,
        cli_commands: rows[10] as usize,
        cli_failures: rows[9] as usize,
        uncoded_cli_failures: rows[8] as usize,
        summary: AuditSummary {
            total_receipts: rows[0] as usize,
            explained_receipts: rows[1] as usize,
            acked_receipts: rows[2] as usize,
            unexplained_receipts: rows[3] as usize,
            note_count: rows[4] as usize,
            workaround_count: rows[5] as usize,
            need_count: rows[6] as usize,
            win_count: rows[7] as usize,
            uncoded_cli_failures: rows[8] as usize,
        },
    }
}
