// Only app_product_at is interposed. The pinned product functions run
// unchanged, including all option handling and short-circuiting.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn app_product_at(
    o: Options,
    (name, path): (&str, &Path),
    transport: bool,
    unused: bool,
    resident: Option<(&str, &Path, ResidentKind)>,
    action: BuildAction<'_>,
    canvas: Option<&canvas::CanvasProduct>,
) -> Result<Product> {
    use std::io::Write;
    let (tag, observed) = match action {
        BuildAction::LinkOwn(tag) => (tag as u32, false),
        BuildAction::LinkObserved(tag) => (tag as u32, true),
        _ => panic!("unexpected action"),
    };
    assert!(transport && !unused && resident.is_none() && canvas.is_none());
    let log = std::env::var_os("CORE_JOBS").unwrap();
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .unwrap();
    writeln!(
        file,
        "{o:?} {name:?} {:?} {tag} {observed}",
        path.as_os_str().as_encoded_bytes()
    )
    .unwrap();
    if observed && STOP.with(|s| s.get()) {
        return Err(Failure::Internal("stop after first".into()));
    }
    Ok(Product {
        bundle: path.into(),
        executable: PathBuf::new(),
        identifier: tag.to_string(),
        executable_bytes: 0,
        bundle_bytes: 0,
        ledger: Default::default(),
    })
}
#[cfg(test)]
thread_local! {static STOP: std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[test]
fn product_boundaries() {
    use std::os::unix::ffi::OsStrExt;
    let raw = Path::new(std::ffi::OsStr::from_bytes(b"../a\xff"));
    for bits in 0..8 {
        let o = Options {
            simulator: bits & 1 != 0,
            development: bits & 2 != 0,
            reference: bits & 4 != 0,
        };
        let app = "β".repeat(302);
        for product in [
            build_core(o),
            build_core_seed(o),
            build_tier2(o),
            build_app_core(o, &app),
            build_app_core_from(o, "", raw),
            build_app_core_seed(o, "/β"),
        ] {
            assert_eq!(product.is_err(), o.reference);
            if let Err(e) = product {
                use std::io::Write;
                let mut file = fs::OpenOptions::new()
                    .append(true)
                    .open(std::env::var_os("CORE_JOBS").unwrap())
                    .unwrap();
                writeln!(file, "{e}").unwrap();
            }
        }
    }
    assert_eq!(build_dev_device().unwrap().identifier, "3");
    let [a, b] = build_observed_pair().unwrap();
    assert_eq!([a.identifier.as_str(), b.identifier.as_str()], ["0", "1"]);
    STOP.with(|s| s.set(true));
    assert!(build_observed_pair().is_err());
}
