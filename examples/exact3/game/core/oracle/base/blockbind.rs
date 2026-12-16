use exact_game_core::PagedMap;
include!("blockbind_def.rs");

fn sample(map:&Map, keys:&[i32]) {
    assert_eq!(map.len(),keys.len());
    let mut hash=0u64;
    for k in keys {
        let v=*map.get(k).unwrap();
        hash=hash.wrapping_mul(65599).wrapping_add(u64::from(*k as u32));
        hash=hash.wrapping_mul(65599).wrapping_add(u64::from(v));
    }
    println!("{}\n{hash}",map.len());
}

fn main() {
    let mut maps=[Map::new(),Map::new()];
    let mut order=[Vec::new(),Vec::new()];
    let mut next=0u32;
    // 0 append a batch, 1 replace, 2 swap-remove, 3 fork, 4 clear.
    for (op,i,n,value) in [
        (0,0,511,2u32), (3,0,0,0), (0,0,2,7), (1,1,1,90),
        (0,1,1,42), (1,0,512,0), (3,0,0,0), (2,1,1,0),
        (1,0,0,u32::MAX), (2,0,512,0), (0,0,514,21), (3,0,0,0),
        (2,0,511,0), (2,0,700,0), (2,1,1024,0), (2,1,1024,0),
        (1,1,513,31), (2,1,513,0), (2,1,0,0), (4,0,0,0),
        (3,1,0,0), (4,1,0,0), (2,0,10,0), (1,0,10,13)
    ] {
        eprintln!("{op}\n{i}\n{n}\n{value}");
        let mut old=None;
        match op {
            0 => for j in 0..n {
                let key=(next as i32)-516;
                next+=1;
                assert_eq!(maps[i].insert(key,value+j as u32),None);
                order[i].push(key);
            },
            1 => old=maps[i].insert(order[i][n],value),
            2 => old=maps[i].remove(&order[i].swap_remove(n)),
            3 => { maps[1-i]=maps[i].clone();order[1-i]=order[i].clone(); },
            4 => { maps[i]=Map::new();order[i].clear(); },
            _ => unreachable!(),
        }
        println!("{}",old.map_or(u64::MAX,u64::from));
        for j in 0..2 {sample(&maps[j],&order[j]);}
    }
}
