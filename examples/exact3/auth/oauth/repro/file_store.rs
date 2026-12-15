// As an example in the pinned OAuth workspace, report whether the public
// file backend can supply the lease requested by file_lease.lsrk.
use exact_secrets::{LeasedBackend, LoggedFileBackend};
fn main() {
    let root = tempfile::tempdir().unwrap();
    let backend = LoggedFileBackend::new(root.path(), Default::default());
    let result = backend
        .oauth_store()
        .and_then(|store| store.try_lease().map(drop));
    println!("{result:?}");
}
