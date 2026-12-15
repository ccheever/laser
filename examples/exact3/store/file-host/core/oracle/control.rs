#[test]
fn fh_core_control() {
    use std::io::{ErrorKind, Write};
    let rank = |kind| match kind {
        ErrorKind::NotFound => 1,
        ErrorKind::PermissionDenied => 5,
        ErrorKind::StorageFull => 3,
        _ => 4,
    };
    let mut out = fs::File::create(std::env::var_os("FH_CONTROL_TRACE").unwrap()).unwrap();
    for op in [2, 6, 108, 16, 17, 22] {
        for armed in [false, true] {
            for mode in 0..8 {
                if mode == 5 && matches!(op, 16 | 17) {
                    continue;
                }
                if mode == 6 && !matches!(op, 17 | 22) {
                    continue;
                }
                if mode == 7 && op != 16 {
                    continue;
                }
                let temp = tempfile::tempdir().unwrap();
                let path = temp.path().join("subject");
                let old = mode == 5;
                if matches!(op, 108 | 22) && !old || old && op == 6 {
                    fs::create_dir(&path).unwrap();
                }
                let file = if matches!(op, 16 | 17) || op == 2 && old {
                    Some(File::create(&path).unwrap())
                } else {
                    None
                };
                let mut n = Names::default();
                n.medium.borrow_mut().counted = mode != 6;
                if mode == 7 {
                    n.medium.borrow_mut().free = Some(0);
                }
                if armed {
                    n.arm();
                }
                let fault = match mode {
                    1 => Some(ErrorKind::NotFound),
                    2 => Some(ErrorKind::PermissionDenied),
                    3 => Some(ErrorKind::StorageFull),
                    4 => Some(ErrorKind::Other),
                    _ => None,
                };
                n.inject(move |_| fault);
                let result = match op {
                    2 => n.fresh(&path).map(drop),
                    6 => n.mkdir(&path),
                    108 => n.rmdir(&path),
                    16 => n.resize(file.as_ref().unwrap(), 513),
                    17 => n.barrier(file.as_ref().unwrap()),
                    22 => n.directory(&path),
                    _ => unreachable!(),
                };
                let status = result.as_ref().err().map_or(0, |e| rank(e.kind()));
                let errno = result
                    .as_ref()
                    .err()
                    .and_then(|e| e.raw_os_error())
                    .unwrap_or(0);
                let events = n.events.borrow();
                assert!(events.len() <= 1);
                if let Some(event) = events.first() {
                    match (op, event) {
                        (2, NativeOp::Create(_, p))
                        | (6, NativeOp::Mkdir(p))
                        | (108, NativeOp::Rmdir(p))
                        | (22, NativeOp::Directory(p)) => assert_eq!(p, &path),
                        (16, NativeOp::Truncate(_, 513)) | (17, NativeOp::Sync(_)) => {}
                        _ => panic!("{event:?}"),
                    }
                }
                let medium = n.medium.borrow();
                let failed = n.failed.as_ref().map_or(0, |p| rank(p.0));
                let stop = n.check().err().map_or(0, |e| rank(e.kind()));
                let resized = if op == 16 {
                    path.metadata().unwrap().len()
                } else {
                    0
                };
                writeln!(out,"control {op} {} {} {errno} {} {} {status} {} {} {} {} {failed} {stop} {resized}",u8::from(armed),fault.map_or(0,rank),u8::from(mode!=6),u8::from(mode==7),events.len(),n.made.len(),medium.syncs,u8::from(medium.refused)).unwrap();
            }
        }
    }
}
