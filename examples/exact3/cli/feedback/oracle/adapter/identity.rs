use crate::bridge::library as k;

fn name(id: u32) -> String {
    let mut b = [0; 64];
    let n = k::xcli_identity_text(id, &mut b).unwrap();
    std::str::from_utf8(&b[..n as usize]).unwrap().to_owned()
}
fn bytes(op: u32, s: &[u8], key: &[u8], cap: usize) -> String {
    let mut tmp = vec![0; if op >= 3 { s.len() + key.len() + 16 } else { 0 }];
    let mut out = vec![0; cap];
    let n = k::xcli_identity_bytes(op, s, key, &mut tmp, &mut out).unwrap();
    out.truncate(n.try_into().unwrap());
    String::from_utf8(out).unwrap()
}
pub fn sha256_hex(data: &[u8]) -> String {
    bytes(2, data, &[], 64)
}
pub fn hex_encode(data: &[u8]) -> String {
    bytes(0, data, &[], data.len() * 2)
}
pub fn mint_uuid_v4() -> String {
    let mut b = [0; 16];
    let _ = getrandom::fill(&mut b);
    bytes(1, &b, &[], 36)
}
fn environment(kind: u32) -> (PathBuf, bool) {
    let mut st = [0, kind];
    let mut op = k::xcli_environment(0, false, &[], &mut st).unwrap();
    let mut value = String::new();
    let mut path = PathBuf::new();
    loop {
        let ok = match op {
            1..=3 | 9..=16 | 19 => {
                let key = if op <= 3 { op - 1 } else { op };
                match env::var(name(key)) {
                    Ok(s) => {
                        value = s;
                        true
                    }
                    Err(_) => false,
                }
            }
            4 => {
                path = env::temp_dir();
                true
            }
            17 | 18 => Path::new(&name(op)).exists(),
            30 => return (value.into(), false),
            31 => return (PathBuf::from(value).join(name(3)), false),
            32 => return (path.join(name(4)), false),
            33 | 34 => return (path, op == 34),
            _ => panic!("invalid environment request"),
        };
        op = k::xcli_environment(op, ok, value.as_bytes(), &mut st).unwrap();
    }
}
pub fn config_root_dir() -> PathBuf {
    environment(0).0
}
pub fn consent_config_path() -> PathBuf {
    config_root_dir().join(name(5)).join(name(6))
}
pub fn salt_file_path() -> PathBuf {
    config_root_dir().join(name(7)).join(name(8))
}
pub fn is_globally_disabled() -> bool {
    environment(1).1
}
pub fn is_ephemeral_env() -> bool {
    environment(2).1
}
pub fn is_agent_sandbox_env() -> bool {
    environment(3).1
}

fn git_path(project_dir: &Path, id: u32) -> Option<PathBuf> {
    let result = Command::new(name(23))
        .args([name(24), name(id)])
        .current_dir(project_dir)
        .output();
    let (ok, data) = match result {
        Ok(out) => (out.status.success(), out.stdout),
        Err(_) => (false, vec![]),
    };
    let value = String::from_utf8_lossy(&data);
    let mut d = vec![0; value.len()];
    let n = k::xcli_git(ok, value.as_bytes(), &mut d).unwrap();
    d.truncate(n.try_into().unwrap());
    (n > 0).then(|| PathBuf::from(String::from_utf8(d).unwrap()))
}
pub fn git_common_dir(project_dir: &Path) -> Option<PathBuf> {
    git_path(project_dir, 25)
}
pub fn git_toplevel(project_dir: &Path) -> Option<PathBuf> {
    git_path(project_dir, 26)
}
pub fn canonical_project_key(project_dir: &Path) -> String {
    let mut st = [0];
    let mut op = k::xcli_project_key(0, false, &mut st).unwrap();
    let mut path = project_dir.to_owned();
    let mut canonical = PathBuf::new();
    loop {
        let ok = match op {
            1 => match git_common_dir(project_dir) {
                Some(p) => {
                    path = p;
                    true
                }
                None => false,
            },
            2 => path.is_absolute(),
            3 => {
                path = project_dir.join(path);
                true
            }
            4 => match fs::canonicalize(&path) {
                Ok(p) => {
                    canonical = p;
                    true
                }
                Err(_) => false,
            },
            5 => return path.to_string_lossy().into_owned(),
            6 => return canonical.to_string_lossy().into_owned(),
            _ => panic!("invalid project key operation"),
        };
        op = k::xcli_project_key(op, ok, &mut st).unwrap();
    }
}
fn salt(reset: bool) -> Result<Vec<u8>, String> {
    let path = salt_file_path();
    let mut buf = vec![];
    let mut st = [0; 2];
    let mut op = k::xcli_salt(0, reset, 0, &mut st).unwrap();
    let mut error = String::new();
    loop {
        let reply = match op {
            1 => match fs::read(&path) {
                Ok(raw) => {
                    buf = raw;
                    Ok(())
                }
                Err(e) => Err(e.to_string()),
            },
            2 => path
                .parent()
                .map_or(Ok(()), fs::create_dir_all)
                .map_err(|e| e.to_string()),
            3 => {
                let mut raw = [0; 32];
                getrandom::fill(&mut raw)
                    .map(|_| buf = hex_encode(&raw).into_bytes())
                    .map_err(|e| e.to_string())
            }
            4 => fs::write(&path, &buf).map_err(|e| e.to_string()),
            5 => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
                }
                Ok(())
            }
            7 | 8 => return Ok(buf),
            9 => {
                buf.truncate(12);
                return Ok(buf);
            }
            10..=12 => return Err(name(op + 10) + &error),
            _ => panic!("invalid salt operation"),
        };
        let ok = reply.is_ok();
        if let Err(e) = reply {
            error = e
        }
        op = k::xcli_salt(op, ok, buf.len().try_into().unwrap(), &mut st).unwrap();
    }
}
pub fn load_or_create_machine_salt() -> Result<Vec<u8>, String> {
    salt(false)
}
pub fn reset_machine_salt() -> Result<String, String> {
    salt(true).map(|v| String::from_utf8(v).unwrap())
}
pub fn compute_workspace_id(project_dir: &Path) -> String {
    let raw = load_or_create_machine_salt();
    let key = canonical_project_key(project_dir);
    bytes(
        if raw.is_ok() { 3 } else { 4 },
        &raw.unwrap_or_default(),
        key.as_bytes(),
        12,
    )
}
pub fn effective_consent(project_dir: &Path) -> ProjectConsent {
    let disabled = is_globally_disabled();
    let mut direct = None;
    let mut wild = 0;
    if !disabled {
        let mut cfg = load_config();
        direct = cfg.projects.remove(&canonical_project_key(project_dir));
        wild = cfg
            .projects
            .get(&name(29))
            .map_or(0, |item| match item.mode {
                ConsentMode::Ask => 0,
                ConsentMode::Local => 1,
                ConsentMode::Always => 2,
                ConsentMode::Never => 3,
            });
    }
    let mode = match k::xcli_consent(disabled, direct.is_some(), wild).unwrap() {
        0 => ConsentMode::Ask,
        1 => ConsentMode::Local,
        3 => ConsentMode::Never,
        4 => return direct.unwrap(),
        _ => panic!("invalid consent reply"),
    };
    ProjectConsent {
        mode,
        ..Default::default()
    }
}
