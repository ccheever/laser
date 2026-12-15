#[test]
fn cache_limits_and_collisions(){
    use exact_layout::{DeterministicShaper,TextStyle,TextVersion};
    use exact_text::{items::Items,lines::{Prepared,Settings}};
    let make=|s:&str|Prepared::new(&Items::plain(s),&[TextStyle::default()],Settings::default(),&mut DeterministicShaper::default()).unwrap().core;
    let small=make("a");
    let big=make(&"hi".repeat(512));
    let c=small.estimated_bytes().max(64);
    let k=PreparedCacheKey{block_node:NodeKey{index:7,generation:1},run_index:0,block_epoch:Epoch(1),text_digest:11,
        source_len:1,env_revision:0,direction:Direction::Ltr,tab_size_bits:8f64.to_bits()};
    for limit in [0,c-1,c,c*6,big.estimated_bytes(),usize::MAX]{
        let mut t=PreparedCoreCache::with_max_bytes(limit);
        let mut state=17u64;
        for i in 0..96{
            state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let id=(state>>56) as u32%11;
            let key=PreparedCacheKey{run_index:id,..k};
            if i%3==0{let _=t.get(key);}else{let _=t.insert(key,if i%13==0{big.clone()}else{small.clone()});}
        }
        let _=t.insert(k,big.clone());
    }
    let mut t=PreparedCoreCache::default();
    for i in 0..1027{let _=t.insert(PreparedCacheKey{run_index:i,..k},small.clone());}
    for i in [0,1,2,3,4,1024,1025,1026]{let _=t.get(PreparedCacheKey{run_index:i,..k});}
    for ver in [None,Some(TextVersion(0)),Some(TextVersion(u64::MAX))]{
        let _=mix_text_node(u64::MAX,k.block_node,Epoch(u64::MAX),ver);
    }
}
