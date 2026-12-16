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
