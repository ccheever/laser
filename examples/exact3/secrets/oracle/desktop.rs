use super::*;
use exact_secrets::desktop::JournaledFileFallback;
use std::fs;

struct Fake(DesktopPlatform, OsStoreProbe);
impl OsCredentialBackend for Fake {
    fn platform(&self) -> DesktopPlatform {
        self.0
    }
    fn probe(&self) -> OsStoreProbe {
        self.1.clone()
    }
    fn read_target(&self, target: &str) -> Result<Option<String>, SecretStoreError> {
        Ok(Some(target.into()))
    }
    fn write_target(&self, _: &str, _: Option<&str>) -> Result<(), SecretStoreError> {
        Ok(())
    }
}
pub fn emit() {
    let cases = [
        ("com.example.notes", None, None, "api_key"),
        ("com.example.app", None, Some("drive-1"), "oauth"),
        ("com.example.app", None, Some("drive-2"), "oauth"),
        (
            "com.example.app",
            Some("group.com.example.shared"),
            None,
            "session",
        ),
        ("app1", None, None, "drive:d1/token"),
        ("app1", None, Some("d1"), "token"),
        ("app1", None, None, "group:g1/secret"),
        ("app1", Some("g1"), None, "secret"),
        ("app1/drive:d1", None, None, "token"),
        ("app1", None, None, "group:g1/drive:d1/token"),
        ("app1", Some("g1"), Some("d1"), "token"),
        ("app1", None, Some("d1"), "local/audio-fx:apiKey"),
        ("app1", None, Some("d1\n"), "token"),
        ("app.example", None, Some("session-1"), "refresh-key"),
        ("앱%", Some("🌲"), Some("d1"), "/a:≠"),
        ("　", None, None, "token"),
        ("app", Some(""), None, "key"),
        ("app", None, None, "\u{85}"),
    ];
    for (i, (app, group, drive, key)) in cases.into_iter().enumerate() {
        let scope = SecretScope {
            app_id: app.into(),
            app_group: group.map(Into::into),
            drive_scope: drive.map(Into::into),
        };
        println!("pub fn test_sec_target_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,512]=fixed_new()");
        println!("\tlet n=sec_target(app: {},group: {},drive: {},key: {},has_group: {},has_drive: {},edit dst: dst.as_mut_slice())",bytes(app),bytes(group.unwrap_or("")),bytes(drive.unwrap_or("")),bytes(key),group.is_some(),drive.is_some());
        match scope.canonical_target_name(key) {
            Ok(s) => println!(
                "\treturn n=={} and gr_eq(a: dst.as_slice().take(n),b: {})",
                s.len(),
                bytes(&s)
            ),
            Err(SecretStoreError::InvalidKey { reason }) => {
                let code = ["app_id", "app_group", "drive_scope", "secret key"]
                    .iter()
                    .position(|p| reason.starts_with(p))
                    .unwrap()
                    + 1;
                println!("\treturn n=={code}");
            }
            _ => panic!(),
        }
    }
    let scope = SecretScope {
        app_id: "com.example.notes".into(),
        app_group: None,
        drive_scope: None,
    };
    let tmp = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    open_results(tmp.path());
    println!("pub fn test_sec_probes() -> bool:\n\tfacets no_gc");
    for linux in [false, true] {
        for configured in [false, true] {
            for (probe, state) in [
                OsStoreProbe::Available,
                OsStoreProbe::Locked {
                    reason: "keyring locked".into(),
                },
                OsStoreProbe::Absent,
            ]
            .into_iter()
            .enumerate()
            {
                let platform = if linux {
                    DesktopPlatform::LinuxSecretService
                } else {
                    DesktopPlatform::AppleKeychain
                };
                let store = DesktopSecretStore::new(
                    scope.clone(),
                    Fake(platform, state),
                    configured.then(|| tmp.path().join("fb")),
                )
                .unwrap();
                let code = match store.read_secret("token") {
                    Ok(Some(_)) => 0,
                    Ok(None) => 1,
                    Err(SecretStoreError::Unavailable { reason }) if reason == "keyring locked" => {
                        2
                    }
                    Err(SecretStoreError::Unavailable { reason })
                        if reason.starts_with("Linux") =>
                    {
                        3
                    }
                    Err(SecretStoreError::Unavailable { .. }) => 4,
                    _ => panic!(),
                };
                println!("\tif sec_route(probe: {probe},linux: {linux},configured: {configured})!={code}: return false");
            }
        }
    }
    println!("\treturn true");
    let dir = tmp.path().join("slots");
    let fb = JournaledFileFallback::open(dir.clone()).unwrap();
    let key = scope.canonical_target_name("api_key").unwrap();
    println!("pub fn test_sec_slots() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,64]=fixed_new()");
    for (i, value) in ["v1", "v2"].into_iter().enumerate() {
        fb.write(&key, Some(value)).unwrap();
        let seq = i + 1;
        let slot = fs::read_to_string(dir.join(format!("secrets.slot{}.json", seq % 2))).unwrap();
        let (entries, hash) = slot
            .split_once("\"entries\":")
            .unwrap()
            .1
            .split_once(",\"sha256\":\"")
            .unwrap();
        println!("\tif not sec_digest(s: {},slot: true,sequence: {seq},edit dst: dst.as_mut_slice()): return false",bytes(entries));
        println!(
            "\tif not gr_eq(a: dst.as_slice(),b: {}): return false",
            bytes(&hash[..64])
        );
        let event = &fb.read_journal().unwrap()[i];
        println!("\tif not sec_digest(s: {},slot: false,sequence: 0,edit dst: dst.as_mut_slice()): return false",bytes(&key));
        println!(
            "\tif not gr_eq(a: dst.as_slice(),b: {}): return false",
            bytes(&event.target_hash)
        );
    }
    for (a, b) in [(2, 2), (1, 2), (1, 1), (0, 1), (1, 0), (0, 0)] {
        for (index, kind) in [a, b].into_iter().enumerate() {
            let p = dir.join(format!("secrets.slot{index}.json"));
            if kind == 1 {
                fs::write(&p, b"{torn-json").unwrap();
            }
            if kind == 0 {
                if p.exists() { fs::remove_file(p).unwrap(); }
            }
        }
        let code = match fb.read(&key) {
            Ok(Some(v)) if v == "v2" => 0,
            Ok(Some(v)) if v == "v1" => 1,
            Ok(None) => 2,
            Err(SecretStoreError::Corrupted { reason }) if reason == "both checksummed secret slots are corrupted" => 3,
            _ => panic!(),
        };
        println!("\tif sec_latest(a: {a},b: {b},first: 2,second: 1)!={code}: return false");
    }
    println!("\treturn true");
}

#[cfg(unix)]
fn open_results(tmp: &std::path::Path) {
    let dir = tmp.join("link");
    let store = JournaledFileFallback::open(dir.clone()).unwrap();
    let slot = dir.join("secrets.slot1.json");
    let outside = tmp.join("outside.txt");
    fs::write(&outside, b"outside").unwrap();
    println!("pub fn test_sec_slot_open() -> bool:\n\tfacets no_gc");
    assert_eq!(store.read("k").unwrap(), None);
    println!("\tif sec_open_read(missing: true,looped: false,failed: true,regular: false)!=1: return false");
    std::os::unix::fs::symlink(&outside, &slot).unwrap();
    let error = store.write("k", Some("v")).unwrap_err();
    assert!(matches!(error, SecretStoreError::SymlinkRefused {path} if path==slot));
    assert_eq!(fs::read(&outside).unwrap(), b"outside");
    println!("\tif sec_open_read(missing: false,looped: true,failed: true,regular: false)!=2: return false");
    fs::remove_file(&slot).unwrap();
    fs::create_dir(&slot).unwrap();
    let error = store.read("k").unwrap_err();
    assert!(matches!(error, SecretStoreError::Io {message} if message.ends_with("is not a regular file")));
    println!("\treturn sec_open_read(missing: false,looped: false,failed: false,regular: false)==4");
}
