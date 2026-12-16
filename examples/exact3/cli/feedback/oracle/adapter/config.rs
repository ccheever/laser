pub fn config(op: u32, raw: &[u8], key: &str, label: &str, flag: bool) -> (Vec<u8>, [u32; 2]) {
    let mut tmp = vec![0; raw.len() + key.len() + label.len()];
    let mut rows = vec![0; 7 + 5 * (raw.len() / 6)];
    let mut info = [0; 2];
    let mut d = vec![0; tmp.len() + 192];
    loop {
        let n = k::xcli_config(
            op,
            raw,
            key.as_bytes(),
            label.as_bytes(),
            flag,
            &mut tmp,
            &mut rows,
            &mut d,
            &mut info,
        )
        .unwrap();
        if n == -1 {
            d.resize(d.len() * 2, 0);
            continue;
        }
        d.truncate(n.try_into().unwrap());
        return (d, info);
    }
}
pub fn load_config() -> Vec<u8> {
    fs::read(consent_config_path()).unwrap_or_default()
}
pub fn save_config(body: &[u8]) -> Result<(), String> {
    let path = consent_config_path();
    let mut error = String::new();
    let mut buf = [0; 64];
    let mut pending = [0];
    let mut op = k::xcli_cfg_write(0, false, &mut pending, &mut buf).unwrap();
    loop {
        let result = match op {
            1 => path.parent().map_or(Ok(()), fs::create_dir_all),
            2 => fs::write(&path, body),
            3 => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
                }
                Ok(())
            }
            4 => return Ok(()),
            n if n < 0 => {
                return Err(String::from_utf8(buf[..(-n) as usize].to_vec()).unwrap() + &error)
            }
            _ => panic!("invalid configuration request"),
        };
        let ok = result.is_ok();
        if let Err(e) = result {
            error = e.to_string()
        }
        op = k::xcli_cfg_write(op as u32, ok, &mut pending, &mut buf).unwrap();
    }
}
pub fn effective_consent(project_dir: &Path) -> ProjectConsent {
    let disabled = is_globally_disabled();
    let (raw, key) = if disabled {
        (vec![], String::new())
    } else {
        (load_config(), canonical_project_key(project_dir))
    };
    let (label, [_, bits]) = config(1, &raw, &key, "", disabled);
    ProjectConsent {
        mode: match bits & 3 {
            0 => ConsentMode::Ask,
            1 => ConsentMode::Local,
            2 => ConsentMode::Always,
            _ => ConsentMode::Never,
        },
        include_surface: bits & 4 != 0,
        cohort_project_id: (bits & 8 != 0).then(|| String::from_utf8(label).unwrap()),
    }
}
