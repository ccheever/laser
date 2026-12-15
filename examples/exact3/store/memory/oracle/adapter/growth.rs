use exact_store_api::{Batch, Durability, Operation, Store, StoreDirectory};
use exact_store_memory::Directories;
use std::path::Path;

#[test]
fn growth_preserves_held_leases_and_repeated_reads() {
    let dirs = Directories::default();
    let path = Path::new("/a");
    let mut first = dirs.open(path, 1).unwrap();
    let peers: Vec<_> = (0..40).map(|_| dirs.open(path, 1).unwrap()).collect();
    for len in [1, 1025, 8192, 3] {
        let value = vec![len as u8; len];
        let b = Batch::new([Operation::Put(b"k".to_vec(), value.clone())]).unwrap();
        first.commit(&b, Durability::Strict).unwrap();
        let copies = peers[39].get_many(&[b"k".as_slice(); 17]).unwrap();
        assert_eq!(copies, vec![Some(value); 17]);
    }
    drop(peers);
    drop(first);
    assert_eq!(dirs.open_next(path).unwrap().1, 2);
}
