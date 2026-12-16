fn decode_sent(raw: &str) -> Result<Vec<SentReceipt>, String> {
    let mut state = [0; 135];
    let mut cells = [0; 5];
    let mut all = vec![];
    let mut text = vec![0; raw.len()];
    loop {
        let n = k::xcli_sent_read(raw.as_bytes(), &mut state, &mut text, &mut cells).unwrap();
        if n == 0 {
            return Ok(all);
        }
        if n == -1 {
            // Retain the pin's exact line and column on rejection.
            // A disagreement is a defect, never a Rust data fallback.
            return Err(serde_json::from_str::<Vec<SentReceipt>>(raw)
                .unwrap_err()
                .to_string());
        }
        assert!(n > 0);
        let field = |i: usize| {
            let a = cells[i] as u32 as usize;
            std::str::from_utf8(&text[a..a + (cells[i] >> 32) as usize])
                .unwrap()
                .to_owned()
        };
        all.push(SentReceipt {
            id: field(0),
            delete_token: field(1),
            session_id: field(2),
            sent_at: field(3),
            endpoint: field(4),
        })
    }
}
fn sent_packet(all: &[SentReceipt]) -> Vec<u8> {
    let mut g = vec![];
    for r in all {
        for s in [
            &r.id,
            &r.delete_token,
            &r.session_id,
            &r.sent_at,
            &r.endpoint,
        ] {
            g.extend_from_slice(&(s.len() as u32).to_le_bytes());
            g.extend_from_slice(s.as_bytes());
        }
    }
    g
}
fn encode_sent(all: &[SentReceipt]) -> Vec<u8> {
    let g = sent_packet(all);
    let mut d = vec![0; g.len() + 128 * all.len() + 2];
    loop {
        let n = k::xcli_sent_write(&g, &mut d).unwrap();
        if n == -1 {
            d.resize(d.len() * 2, 0);
            continue;
        }
        d.truncate(n.try_into().unwrap());
        return d;
    }
}
fn sent_access<T>(
    path: &Path,
    mut update: Option<impl FnOnce(&mut Vec<SentReceipt>) -> Result<T, String>>,
) -> Result<(Vec<SentReceipt>, Option<T>), String> {
    let edit = update.is_some();
    let mut op = 0;
    let mut st = [0; 2];
    let mut result = Ok(());
    let mut missing = false;
    let mut raw = String::new();
    let mut all = vec![];
    let mut value = None;
    let mut bytes = vec![];
    loop {
        op = k::xcli_sent_step(op, edit, result.is_ok(), missing, &mut st).unwrap();
        result = match op {
            1 => fs::read_to_string(path).map(|s| raw = s).map_err(|e| {
                missing = e.kind() == std::io::ErrorKind::NotFound;
                format!("read {}: {e}", path.display())
            }),
            2 => decode_sent(&raw)
                .map(|v| all = v)
                .map_err(|e| format!("parse {}: {e}", path.display())),
            3 => update.take().unwrap()(&mut all).map(|v| value = Some(v)),
            4 => {
                bytes = encode_sent(&all);
                Ok(())
            }
            5 => write_atomic(path, &bytes),
            6 => return Ok((all, value)),
            7 => return Err(result.unwrap_err()),
            _ => unreachable!(),
        }
    }
}
fn read_sent_receipts(path: &Path) -> Result<Vec<SentReceipt>, String> {
    sent_access(
        path,
        None::<fn(&mut Vec<SentReceipt>) -> Result<(), String>>,
    )
    .map(|v| v.0)
}
fn update_sent_receipts<T>(
    cwd: &Path,
    update: impl FnOnce(&mut Vec<SentReceipt>) -> Result<T, String>,
) -> Result<T, String> {
    let root = feedback_root(cwd);
    let path = root.join("sent.json");
    with_file_lock(&root.join(".sent.lock"), || {
        sent_access(&path, Some(update)).map(|v| v.1.unwrap())
    })
}
