// A host omission differs from an error returned by the observer before
// lstat. In particular the latter must never trigger publication.
#[test]
fn fh_core_metadata() {
    use std::io::{ErrorKind, Write};
    use std::os::unix::fs::symlink;
    let mut log = fs::File::create(std::env::var_os("FH_METADATA_TRACE").unwrap()).unwrap();
    let root = tempfile::tempdir().unwrap();
    let regular = root.path().join("selector");
    let missing = root.path().join("missing");
    let link = root.path().join("link");
    let nested = regular.join("nested");
    fs::write(&regular, b"hello").unwrap();
    symlink(&missing, &link).unwrap();
    let rank = |e| match e {
        ErrorKind::NotFound => 1,
        ErrorKind::PermissionDenied => 5,
        ErrorKind::StorageFull => 3,
        _ => 4,
    };
    for path in [&regular, &missing, &link, &nested, root.path()] {
        for fault in [
            None,
            Some(ErrorKind::NotFound),
            Some(ErrorKind::PermissionDenied),
            Some(ErrorKind::StorageFull),
            Some(ErrorKind::Other),
        ] {
            let mut n = Names::default();
            n.inject(move |op| matches!(op, NativeOp::Exists(_)).then_some(fault).flatten());
            let answer = n.metadata(path);
            assert!(matches!(n.events.borrow().as_slice(),[NativeOp::Exists(p)] if p==path));
            let (status, present) = match answer {
                Ok(Some(m)) => {
                    assert_eq!(m.file_type().is_symlink(), path == &link);
                    (0, 1)
                }
                Ok(None) => (0, 0),
                Err(e) => (rank(e.kind()), 0),
            };
            let raw = if fault.is_none() {
                path.symlink_metadata()
                    .err()
                    .map_or(0, |e| e.raw_os_error().unwrap())
            } else {
                0
            };
            writeln!(
                log,
                "metadata {} {raw} {status} {present}",
                fault.map_or(0, rank)
            )
            .unwrap();
        }
    }
    for armed in [false, true] {
        for stop in [false, true] {
            for fault in [
                None,
                Some(ErrorKind::NotFound),
                Some(ErrorKind::PermissionDenied),
                Some(ErrorKind::StorageFull),
                Some(ErrorKind::Other),
            ] {
                let mut n = Names::default();
                if armed {
                    n.arm();
                }
                if stop {
                    n.medium.borrow_mut().defect = super::explore_tests::Defect::ReadStops;
                }
                n.inject(move |op| matches!(op, NativeOp::Read(_)).then_some(fault).flatten());
                let result = n.read(&regular);
                assert!(matches!(n.events.borrow().as_slice(),[NativeOp::Read(p)] if p==&regular));
                let code = result.err().map_or(0, |e| rank(e.kind()));
                let stopped = n.check().err().map_or(0, |e| rank(e.kind()));
                let failed = n.failed.as_ref().map_or(0, |p| rank(p.0));
                writeln!(
                    log,
                    "read_event {} {} {} {code} {} {failed} {stopped}",
                    u8::from(armed),
                    u8::from(stop),
                    fault.map_or(0, rank),
                    u8::from(n.armed())
                )
                .unwrap();
            }
        }
    }
    for stale in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let to = tmp.path().join("selector");
        let from = to.with_extension("stage");
        if stale {
            fs::write(&from, b"old").unwrap();
        }
        let mut n = Names::default();
        n.arm();
        n.inject(|op| matches!(op, NativeOp::Exists(_)).then_some(ErrorKind::NotFound));
        let result = n.bytes(&to, b"new").map_err(|e| e.kind());
        assert_eq!(result, Err(ErrorKind::NotFound), "stale {stale}");
        assert!(!to.exists());
        assert_eq!(n.events.borrow().len(), 1);
        assert_eq!(from.exists(), stale);
        if stale {
            assert_eq!(fs::read(&from).unwrap(), b"old");
        }
        assert!(n.failed.is_none() && n.stopped.is_none());
    }
}
