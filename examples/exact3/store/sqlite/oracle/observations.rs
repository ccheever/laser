// Run in the private module of each scratch tree, after the stock suites.
#[cfg(test)]
mod runtime_observations {
    use super::*;

    #[test]
    fn exclusive_lease_lifetime() {
        let dir = tempfile::tempdir().unwrap();
        let mut lease = Lease::create(dir.path()).unwrap();
        assert!(!lease.held);
        lease.claim(LeaseMode::Exclusive).unwrap();
        assert!(lease.held);
        lease.release().unwrap();
        assert!(!lease.held);
    }

    #[test]
    fn allocated_bytes_across_files() {
        let dir = tempfile::tempdir().unwrap();
        let store = SqliteDirectory.open(dir.path(), 1).unwrap();
        let observed = store.space().unwrap();
        let len = |name| match fs::metadata(dir.path().join(name)) {
            Ok(m) => m.len(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => 0,
            Err(e) => panic!("{e}"),
        };
        let disk = [FILE, WAL, SIDECARS[1], SIDECARS[2]]
            .map(len)
            .into_iter()
            .sum::<u64>();
        assert!(disk > 0);
        assert_eq!(observed.disk, disk);
        assert_eq!(observed.reclaimable, len(WAL));
        SqliteDirectory.close(store).unwrap();
    }

    #[test]
    fn publication_failure_text() {
        let detail = io::Error::new(io::ErrorKind::StorageFull, "quota");
        assert_eq!(
            unknown_outcome(detail),
            Refusal::HostFailure(
                "the store's name is published and the store may be found on reopen: quota".into()
            )
        );
        assert_eq!(
            published(Refusal::Full),
            Refusal::HostFailure(
                "the store's name is published and the store may be found on reopen: out of space"
                    .into()
            )
        );
    }

    #[test]
    fn raw_directory_names() {
        #[cfg(not(unix))]
        println!("raw_names=unsupported");
        #[cfg(unix)]
        {
            use exact_store_api::StoreKind;
            use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

            let temp = tempfile::tempdir().unwrap();
            let root = temp.path();
            let mut name = [b'a'; 32];
            name[31] = 0xff;
            let bad = root.join(OsStr::from_bytes(&name));
            if let Err(e) = fs::create_dir(&bad) {
                if matches!(e.raw_os_error(), Some(libc::EILSEQ | libc::EINVAL)) {
                    println!("raw_names=unsupported");
                    return;
                }
                panic!("creating raw directory entry: {e}");
            }
            // The same version 3 log under an ASCII incarnation is a marker.
            let log = b"ExBS\r\n\x1a\0\x03\0\x02\0\xf7\x8c\xa9\x1b";
            fs::write(bad.join("l0"), log).unwrap();
            assert!(
                fs::read_dir(root)
                    .unwrap()
                    .next()
                    .unwrap()
                    .unwrap()
                    .file_name()
                    .to_str()
                    .is_none()
            );
            assert_eq!(kind::before_sqlite(root), Ok(()));
            let good = root.join("a".repeat(32));
            fs::create_dir(&good).unwrap();
            let invalid_log = good.join(OsStr::from_bytes(b"l\xff"));
            fs::write(&invalid_log, log).unwrap();
            assert_eq!(kind::before_sqlite(root), Ok(()));
            fs::rename(invalid_log, good.join("l0")).unwrap();
            assert_eq!(
                kind::before_sqlite(root),
                Err(Refusal::DifferentStoreKind {
                    found: StoreKind::NativeFileDirectory
                })
            );
            println!("raw_names=outer,inner,valid");
        }
    }
}
