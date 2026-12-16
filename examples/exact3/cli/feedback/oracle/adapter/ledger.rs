use crate::bridge::library as k;

pub fn format_utc_rfc3339(epoch_secs: u64) -> String {
    let mut d = [0; 40];
    let n = k::xcli_utc(epoch_secs, &mut d).unwrap();
    std::str::from_utf8(&d[..n as usize]).unwrap().to_owned()
}

pub fn is_safe_session_id(s: &str) -> bool {
    k::xcli_sid(s.as_bytes()).unwrap()
}

pub fn resolve_or_create_active_session(
    project_dir: &Path,
    default_label: Option<String>,
) -> Result<SessionMeta, String> {
    let now = now_epoch_secs();
    let mut st = [0; 3];
    let mut name = [0; 64];
    let mut op = k::xcli_resume(0, false, false, now, 0, &[], &mut st, &mut name).unwrap();
    let mut meta = None;
    loop {
        let mut text = String::new();
        let ok = match op {
            1 => env::var("EXACT3_FEEDBACK_SESSION")
                .map(|s| text = s)
                .is_ok(),
            2 => fs::read_to_string(active_pointer_path(project_dir))
                .map(|s| text = s)
                .is_ok(),
            3 => {
                let id = std::str::from_utf8(&name[..st[2] as usize]).unwrap();
                meta = load_session_meta(project_dir, id);
                meta.is_some()
            }
            4 => {
                let m = meta.as_mut().unwrap();
                m.last_activity_epoch = now;
                save_session_meta(project_dir, m).is_ok()
            }
            5 => return begin_session(project_dir, default_label),
            6 => return Ok(meta.unwrap()),
            _ => panic!("invalid session operation"),
        };
        let (sealed, last) = meta
            .as_ref()
            .map_or((false, 0), |m| (m.sealed, m.last_activity_epoch));
        op = k::xcli_resume(
            op,
            ok,
            sealed,
            now,
            last,
            text.as_bytes(),
            &mut st,
            &mut name,
        )
        .unwrap();
    }
}

pub fn append_cli_telemetry(
    project_dir: &Path,
    sid: &str,
    mut line: CliTelemetryLine,
) -> Result<(), String> {
    let dir = session_dir(project_dir, sid);
    with_file_lock(&dir.join(".telemetry.lock"), || {
        let path = dir.join("telemetry.jsonl");
        let seq_path = dir.join("telemetry.seq");
        let mut all = read_jsonl::<CliTelemetryLine>(&path);
        let stored = fs::read_to_string(&seq_path).unwrap_or_default();
        let n = k::xcli_seq(stored.as_bytes(), 0).unwrap();
        let keys = all
            .iter()
            .map(|v| k::xcli_seq(v.id.as_bytes(), 1).unwrap())
            .collect::<Vec<_>>();
        let exits = all
            .iter()
            .chain(std::iter::once(&line))
            .map(|v| u8::from(v.exit == 0))
            .collect::<Vec<_>>();
        let mut remove = vec![0; exits.len()];
        let mut id = [0; 22];
        let mut seq = [0; 20];
        let size = k::xcli_ledger(false, n, &keys, &exits, &mut remove, &mut seq, &mut id).unwrap();
        assert!(size >= 0);
        line.id = std::str::from_utf8(&id[..size as usize % 256])
            .unwrap()
            .to_owned();
        all.push(line);
        let mut out = String::new();
        for (item, skip) in all.iter().zip(remove) {
            if skip == 0 {
                out.push_str(&serde_json::to_string(item).map_err(|e| e.to_string())?);
                out.push('\n');
            }
        }
        write_atomic(&seq_path, &seq[..size as usize / 256])?;
        write_atomic(&path, out.as_bytes())
    })
}

pub fn append_note(
    project_dir: &Path,
    sid: &str,
    mut note: FeedbackNote,
) -> Result<FeedbackNote, String> {
    let dir = session_dir(project_dir, sid);
    with_file_lock(&dir.join(".notes.lock"), || {
        let path = dir.join("notes.jsonl");
        let existing = read_jsonl::<FeedbackNote>(&path);
        let keys = existing
            .iter()
            .map(|v| k::xcli_seq(v.id.as_bytes(), 2).unwrap())
            .collect::<Vec<_>>();
        let mut id = [0; 22];
        let n = k::xcli_ledger(true, 0, &keys, &[], &mut [], &mut [], &mut id).unwrap();
        note.id = std::str::from_utf8(&id[..n as usize]).unwrap().to_owned();
        append_single_jsonl(&path, &note)?;
        Ok(note)
    })
}
