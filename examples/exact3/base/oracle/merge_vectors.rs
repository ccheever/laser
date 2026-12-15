include!("ordering.rs");
fn merge_vectors() {
    for mode in 0..4 {
        for (i,keys) in [
            vec![],vec![4],vec![7,3],vec![3,3,1,8,0,7,1],
            vec![0,1<<63,1,0,u64::MAX,1<<63,1,1,1],
            (1..=17).rev().collect::<Vec<u64>>(),
        ].into_iter().enumerate() {
            start(i+10*mode as usize);
            let n=keys.len();
            println!("\tvar k: FixedArray[u64, 17]=fixed_new()\n\tvar p: FixedArray[u32, 17]=fixed_new()\n\tvar w: FixedArray[u32, 17]=fixed_new()");
            let mut p:Vec<u32>=(0..n as u32).collect();
            p.sort_by(|&i,&j|compare_key(keys[i as usize],keys[j as usize],mode));
            for (j,x) in keys.iter().enumerate() {println!("\tk[{j}]={x}");}
            println!("\tlet a=k.as_slice().take({n})");
            println!("\tif not base_merge(keys: a, order: {mode}, edit p: p.as_mut_slice().take_mut({n}), edit work: w.as_mut_slice().take_mut({n})): return false");
            for (j,x) in p.iter().enumerate() {println!("\tif p[{j}]!={x}: return false");}
            for key in [0,1,2,3,4,7,1<<63,u64::MAX] {
                println!("\tif base_binary_search(keys: a, p: p.as_slice(), key: {key}, order: {mode})!={}: return false",find_key(&keys,&p,key,mode));
            }
            end();
        }
    }
}
