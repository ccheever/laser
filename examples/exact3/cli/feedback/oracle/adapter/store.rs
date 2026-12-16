pub fn now_epoch_secs() -> u64 {
    let t = SystemTime::now().duration_since(UNIX_EPOCH);
    k::xcli_epoch(t.is_ok(), t.unwrap_or_default().as_secs()).unwrap()
}
pub fn now_rfc3339() -> String {
    format_utc_rfc3339(now_epoch_secs())
}

impl NoteDetail {
    pub fn is_empty(&self) -> bool {
        let fields = [
            &self.expected,
            &self.observed,
            &self.workaround,
            &self.detail,
        ];
        let mut flags = 0;
        for (i, v) in fields.iter().enumerate() {
            flags |= u32::from(v.is_some()) << i
        }
        k::xcli_no_detail(flags).unwrap()
    }
}
fn store_name(id: u32) -> String {
    let mut buf = [0; 16];
    let n = k::xcli_store_name(id, &mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
pub fn feedback_root(project_dir: &Path) -> PathBuf {
    project_dir.join(store_name(0)).join(store_name(1))
}
pub fn session_dir(project_dir: &Path, sid: &str) -> PathBuf {
    feedback_root(project_dir).join(store_name(2)).join(sid)
}
fn active_pointer_path(project_dir: &Path) -> PathBuf {
    feedback_root(project_dir).join(store_name(3))
}

struct PendingStore {
    kind: u32,
    op: u32,
    state: [u32; 4],
    lock: PathBuf,
    path: PathBuf,
}
impl PendingStore {
    fn start(dir: &Path, kind: u32) -> Self {
        let mut state = [0; 4];
        let op = k::xcli_store(kind, 0, false, &mut state).unwrap();
        Self {
            kind,
            op,
            lock: dir.join(store_name(state[2])),
            path: dir.join(store_name(state[3])),
            state,
        }
    }
    fn step(&mut self, reply: &Result<(), String>) {
        self.op = k::xcli_store(self.kind, self.op, reply.is_ok(), &mut self.state).unwrap()
    }
}
pub fn append_cli_telemetry(
    project_dir: &Path,
    sid: &str,
    line: CliTelemetryLine,
) -> Result<(), String> {
    let dir = session_dir(project_dir, sid);
    let mut task = PendingStore::start(&dir, 1);
    let seq_path = dir.join(store_name(11));
    with_file_lock(&task.lock.clone(), || {
        let mut lines = Vec::<CliTelemetryLine>::new();
        let mut candidate = Some(line);
        let mut stored = 0;
        let mut seq = [0; 20];
        let mut count = 0;
        let mut bytes = vec![];
        let mut reply = Ok(());
        loop {
            reply = match task.op {
                1 => {
                    lines = read_jsonl(&task.path);
                    Ok(())
                }
                2 => {
                    let data = fs::read(&seq_path).unwrap_or_default();
                    stored = k::xcli_seq(&data, 0).unwrap();
                    Ok(())
                }
                3 => {
                    let keys = lines
                        .iter()
                        .map(|v| k::xcli_seq(v.id.as_bytes(), 1).unwrap())
                        .collect::<Vec<_>>();
                    lines.push(candidate.take().unwrap());
                    let exits = lines
                        .iter()
                        .map(|v| u8::from(v.exit == 0))
                        .collect::<Vec<_>>();
                    let mut remove = vec![0; exits.len()];
                    let mut id = [0; 22];
                    let size = k::xcli_ledger(
                        false,
                        stored,
                        &keys,
                        &exits,
                        &mut remove,
                        &mut seq,
                        &mut id,
                    )
                    .unwrap();
                    assert!(size >= 0);
                    count = size as usize / 256;
                    lines.last_mut().unwrap().id = std::str::from_utf8(&id[..size as usize % 256])
                        .unwrap()
                        .to_owned();
                    for (item, skip) in lines.iter().zip(remove) {
                        if skip == 0 {
                            item.emit(&mut bytes)
                        }
                    }
                    Ok(())
                }
                4 => write_atomic(&seq_path, &seq[..count]),
                5 => write_atomic(&task.path, &bytes),
                10 | 11 => return reply,
                _ => panic!("unexpected command append request"),
            };
            task.step(&reply);
        }
    })
}
pub fn append_note(
    project_dir: &Path,
    sid: &str,
    mut note: FeedbackNote,
) -> Result<FeedbackNote, String> {
    let mut task = PendingStore::start(&session_dir(project_dir, sid), 2);
    with_file_lock(&task.lock.clone(), || {
        let mut existing = Vec::<FeedbackNote>::new();
        let mut reply = Ok(());
        loop {
            reply = match task.op {
                6 => {
                    existing = read_jsonl(&task.path);
                    Ok(())
                }
                7 => {
                    let keys = existing
                        .iter()
                        .map(|v| k::xcli_seq(v.id.as_bytes(), 2).unwrap())
                        .collect::<Vec<_>>();
                    let mut id = [0; 22];
                    let n = k::xcli_ledger(true, 0, &keys, &[], &mut [], &mut [], &mut id).unwrap();
                    note.id = std::str::from_utf8(&id[..n as usize]).unwrap().to_owned();
                    Ok(())
                }
                8 => append_single_jsonl(&task.path, &note),
                10 | 11 => return reply.map(|_| note),
                _ => panic!("unexpected note append request"),
            };
            task.step(&reply);
        }
    })
}
pub fn append_ack(project_dir: &Path, sid: &str, ack: &ReceiptAck) -> Result<(), String> {
    let mut task = PendingStore::start(&session_dir(project_dir, sid), 3);
    with_file_lock(&task.lock.clone(), || {
        let mut reply = Ok(());
        loop {
            reply = match task.op {
                9 => append_single_jsonl(&task.path, ack),
                10 | 11 => return reply,
                _ => panic!("unexpected acknowledgment append request"),
            };
            task.step(&reply)
        }
    })
}
