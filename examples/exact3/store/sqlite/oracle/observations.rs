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
                "the store's name is published and the store may be found on reopen: out of space".into()
            )
        );
    }
}
