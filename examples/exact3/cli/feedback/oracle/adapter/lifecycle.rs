fn current_git_head(project_dir: &Path) -> Option<String> {
    let reply = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(project_dir)
        .output();
    let (ok, b) = match reply {
        Ok(r) => (r.status.success(), r.stdout),
        Err(_) => (false, vec![]),
    };
    let s = String::from_utf8_lossy(&b);
    let mut text = vec![0; s.len()];
    let n = k::xcli_git(ok, s.as_bytes(), &mut text).unwrap();
    text.truncate(n.try_into().unwrap());
    (n != 0).then(|| String::from_utf8(text).unwrap())
}

fn life(project_dir: &Path, meta: &mut SessionMeta, seal: bool) -> Result<(), String> {
    let now = now_epoch_secs();
    let mut state = [0; 4];
    let mut stamp = [0; 40];
    let mut error = String::new();
    let mut op = k::xcli_lifecycle(0, seal, false, now, &[], &[], &mut state, &mut stamp).unwrap();
    loop {
        let mut text = String::new();
        let ok = match op {
            1 => env::var("EXACT3_FEEDBACK_SESSION")
                .map(|s| meta.session_id = s)
                .is_ok(),
            2 => {
                meta.session_id = mint_uuid_v4();
                true
            }
            3 => env::var("EXPO_FEEDBACK_RUN_ID").map(|s| text = s).is_ok(),
            4 => {
                meta.base_git_head = current_git_head(project_dir);
                true
            }
            5 => {
                let formatted = std::str::from_utf8(&stamp[..state[3] as usize])
                    .unwrap()
                    .to_owned();
                meta.last_activity_epoch = now;
                if state[1] == 1 {
                    meta.sealed = true;
                    meta.ended_epoch = Some(now);
                    meta.ended_at = Some(formatted);
                } else {
                    meta.started_at = formatted;
                    meta.started_epoch = now;
                }
                save_session_meta(project_dir, meta)
                    .map_err(|e| error = e)
                    .is_ok()
            }
            6 => env::var("EXACT3_FEEDBACK_SESSION").is_ok(),
            7 => write_atomic(
                &active_pointer_path(project_dir),
                meta.session_id.as_bytes(),
            )
            .map_err(|e| error = e)
            .is_ok(),
            8 => fs::read_to_string(active_pointer_path(project_dir))
                .map(|s| text = s)
                .is_ok(),
            9 => fs::remove_file(active_pointer_path(project_dir)).is_ok(),
            10 => return Ok(()),
            11 => return Err(error),
            _ => panic!("invalid session request"),
        };
        let arg = if op == 1 { &meta.session_id } else { &text };
        let request = op;
        op = k::xcli_lifecycle(
            op,
            seal,
            ok,
            now,
            arg.as_bytes(),
            meta.session_id.as_bytes(),
            &mut state,
            &mut stamp,
        )
        .unwrap();
        if request == 3 && state[2] == 1 {
            meta.run_id = Some(text)
        }
    }
}

pub fn begin_session(
    project_dir: &Path,
    cohort_project_id: Option<String>,
) -> Result<SessionMeta, String> {
    let mut meta = SessionMeta {
        session_id: String::new(),
        run_id: None,
        started_at: String::new(),
        started_epoch: 0,
        last_activity_epoch: 0,
        ended_at: None,
        ended_epoch: None,
        sealed: false,
        cohort_project_id,
        base_git_head: None,
    };
    life(project_dir, &mut meta, false)?;
    Ok(meta)
}
pub fn seal_session(project_dir: &Path, meta: &mut SessionMeta) -> Result<(), String> {
    life(project_dir, meta, true)
}
