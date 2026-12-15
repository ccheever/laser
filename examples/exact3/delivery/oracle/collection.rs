use super::common::*;
use super::literal;

pub fn replay(){
    for count in [0,1,31,32,33,65] {
        let f=Fixture::new();
        let mut store=f.open();
        let blobs=f.dir.path().join("blobs");
        std::fs::create_dir(&blobs).unwrap();
        for n in 0..count {
            std::fs::write(blobs.join(format!("{n:064x}")),[]).unwrap();
        }
        let removed=store.prune_unreferenced().unwrap();
        println!("del_expect_sweep(count: {count},expected: {removed})");
    }
    for s in ["a".repeat(64),"f".repeat(65),"0".repeat(63),"A".repeat(64),"0".repeat(64)]{
        let f=Fixture::new();
        let mut store=f.open();
        let blobs=f.dir.path().join("blobs");
        std::fs::create_dir(&blobs).unwrap();
        std::fs::write(blobs.join(&s),[]).unwrap();
        let removed=store.prune_unreferenced().unwrap();
        println!("del_digest_name({})=={}",literal(s.as_bytes()),removed==1);
    }
}
