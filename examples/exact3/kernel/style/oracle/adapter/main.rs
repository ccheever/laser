include!("k_build/host.rs");
include!("k_build/mask_overlay.rs");
fn main() {
    let mut task = laser_style::KsRequest::default();
    let mut raw = String::new();
    let mut generated = Vec::new();
    let mut directory = std::path::PathBuf::new();
    let mut failure = None;
    loop {
        task = laser_style::ks_build_action(&task, u32::from(failure.is_some())).unwrap();
        let key = task.key as u32;
        match task.op {
            1 => println!("cargo:rerun-if-changed={}", path(key)),
            2 => match std::fs::read_to_string(path(key)) {
                Ok(s) => raw = s,
                Err(e) => failure = Some(format!("{e:?}")),
            },
            3 => match raw_generate(raw.as_bytes()) {
                Some(s) => generated = s,
                None => failure = Some("invalid schema".to_owned()),
            },
            4 => match std::env::var(path(key)) {
                Ok(s) => directory = s.into(),
                Err(e) => failure = Some(format!("{e:?}")),
            },
            5 => {
                std::fs::write(directory.join("forwarded.rs"), ks_overlay(&generated)).unwrap();
                if let Err(e) = std::fs::write(directory.join(path(key)), &generated) {
                    failure = Some(format!("{e:?}"));
                }
            }
            6 => return,
            7 => panic!("{}: {}", path(key), failure.unwrap()),
            _ => panic!("build canceled"),
        }
    }
}
