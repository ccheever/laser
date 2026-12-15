// Extra integration case for the recovery confirmation path. The same
// source runs in the stock and adapter workspaces.
#[allow(dead_code)]
#[path = "origin/fixture.rs"]
mod fixture;
use exact_collection::Engine;
use exact_collection_api::origin::{OperationId, OriginPort, OriginRefusal};
use exact_store_memory::Directories;
#[test]
fn confirm_only_the_recovered_origin_head() {
    use fixture::*;
    let dirs = Directories::default();
    let mut engine = Engine::new_origin(&SCHEMA, store(&dirs), APP, NAME).unwrap();
    let actual = OriginPort::open(&mut engine, APP, NAME).unwrap();
    assert_eq!(engine.confirm_origin(actual), Ok(()));
    let mut different = actual;
    different.seq = 1;
    assert_eq!(
        engine.confirm_origin(different),
        Err(OriginRefusal::Damaged)
    );
    different = actual;
    different.last_op = Some(OperationId {
        epoch: 0,
        counter: 1,
    });
    assert_eq!(
        engine.confirm_origin(different),
        Err(OriginRefusal::Damaged)
    );
    assert_eq!(engine.confirm_origin(actual), Ok(()));
}
