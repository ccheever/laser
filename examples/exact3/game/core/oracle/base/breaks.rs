use exact_game_core::Entity;
include!("break_index.rs");

fn sample(rows:&[Entity]) {
    let mut hash=0u64;
    for e in rows {
        let pair=(u64::from(e.generation)<<32)|u64::from(e.index);
        hash=hash.wrapping_mul(257).wrapping_add(pair);
    }
    println!("{}",rows.len());
    println!("{hash}");
}

fn main() {
    let mut pending=PendingBreaks::default();
    let mut rows=Vec::new();
    for turn in 0..8u32 {
        // The last slot of a drained vector can be in reach again, but
        // assigned to a different index. Include replacement across turns.
        let mut keys=if turn%2==0 {
            vec![1u32,0,255,256,257,65535,65536,65537,1,0,256]
        } else {
            vec![0u32,1,257,255,256,65537,65536,65535,0,1,257]
        };
        keys.extend((0..32).map(|i|(i*17+turn*5)%67));
        let take=turn%3!=1;
        eprintln!("{}",keys.len());
        eprintln!("{}",u32::from(take));
        for (i,index) in keys.into_iter().enumerate() {
            let generation=if i==0 {u32::MAX} else {turn*64+i as u32};
            eprintln!("{index}");
            eprintln!("{generation}");
            pending.push(&mut rows,Entity{index,generation});
            sample(&rows);
        }
        let preview=rows.clone();
        sample(&preview);
        if take {
            let old=std::mem::take(&mut rows);
            assert_eq!(old,preview);
        }
        sample(&rows);
    }
}
