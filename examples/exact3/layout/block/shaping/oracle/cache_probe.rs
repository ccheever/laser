#[test]
fn shaping_routes_cache(){
    use exact_layout::{DeterministicShaper,TextStyle,FragmentArena};
    use exact_text::{items::Items,lines::{Prepared,Settings}};
    let core=Prepared::new(&Items::plain("key"),&[TextStyle::default()],Settings::default(),&mut DeterministicShaper::default()).unwrap().core;
    let k=PreparedCacheKey{block_node:NodeKey{index:7,generation:1},run_index:0,block_epoch:Epoch(1),text_digest:11,
        source_len:1,env_revision:0,direction:Direction::Ltr,tab_size_bits:8f64.to_bits()};
    for skip in [false,true]{
        for route in ["mix","open","apply","close"]{
            let arena=FragmentArena::default();
            crate::SHAPE_SKIP.with(|s|s.set(if skip{route}else{""}));
            let n=if route=="mix"{mix_text_node(1,k.block_node,k.block_epoch,None)}else{
                let mut t=PreparedCoreCache::default();
                for i in 0..10{let _=t.insert(PreparedCacheKey{run_index:i,..k},core.clone());}
                let hit=t.get(k).is_some();
                Box::new(t).close(&arena);
                if route=="close"{Rc::strong_count(&core) as u64}else{hit as u64}
            };
            crate::SHAPE_SKIP.with(|s|s.set(""));
            eprintln!("\nshaping-bypass {route} {skip} {n}");
        }
    }
}
