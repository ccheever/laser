use super::*;
use std::os::unix::ffi::OsStrExt;

pub fn compare() {
    let mut origins = 0;
    for line in include_str!("regressions/local.jsonl").lines() {
        let (bytes, trust, allowed): (Vec<u8>, bool, bool) = serde_json::from_str(line).unwrap();
        let path = Path::new(std::ffi::OsStr::from_bytes(&bytes));
        let stock = local::require_origin(path, trust);
        assert_eq!(stock.is_ok(), allowed, "stock origin {line}");
        assert_eq!(xtc::xtc_local_require_origin(&bytes, cfg!(debug_assertions), trust).unwrap(),
                   allowed, "K origin {line}");
        if let Err(e) = stock {
            assert_eq!(e.code, "toolchain.origin-invalid");
            assert_eq!(e.reason, driver::reason(13, path, "", 0));
        }
        origins += 1;
    }
    let dir = Path::new("audit-app");
    fs::create_dir_all(dir).unwrap();
    let parent = fs::File::open(dir).unwrap();
    let mut apps = 0;
    for line in include_str!("regressions/confined.jsonl").lines() {
        let (file, kind, length, returned, error): (String, u8, usize, usize, Option<(String, String, Option<String>)>) =
            serde_json::from_str(line).unwrap();
        let path = Path::new(&file);
        let bytes = vec![b' '; length];
        fs::write(dir.join(path), &bytes).unwrap();
        let view = |e: Refusal| (e.code.to_owned(), e.reason, e.remedy);
        let stock = stock_local::read_app_at(&parent, path).map(|(bytes,m)| (bytes,m.len())).map_err(view);
        let mut called = false;
        let actual = driver::drive(&parent, path, kind, 0, "toolchain.app-invalid",
            "toolchain.app-invalid", |j,_| { called |= j[0]==6; })
            .map(|loan| {
                let v = loan.unwrap();
                (v.bytes, v.metadata.unwrap().len())
            }).map_err(view);
        assert!(called, "missing fstat for {line}");
        assert_eq!(stock.as_ref().err(), error.as_ref(), "stock app {line}");
        assert_eq!(stock.as_ref().map_or(0, |v| v.0.len()), returned, "{line}");
        if let Ok((read, size)) = &stock {
            assert!(*size==length as u64 && *read==bytes, "stock app bytes {line}");
        }
        assert!(actual==stock, "app {line} expected {:?}, received {:?}", stock.err(), actual.err());
        apps += 1;
    }
    fs::remove_dir_all(dir).unwrap();
    let sweeps = markers::audit_sweep();
    println!("{}", json!({"read_app_at":apps, "require_origin":origins, "sweep":sweeps}));
}
