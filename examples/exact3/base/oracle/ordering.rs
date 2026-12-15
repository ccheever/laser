fn compare_key(a:u64,b:u64,mode:u32) -> std::cmp::Ordering {
    let cmp=if mode>=2 {(a as i64).cmp(&(b as i64))} else {a.cmp(&b)};
    if mode&1==1 {cmp.reverse()} else {cmp}
}

fn find_key(keys:&[u64],p:&[u32],key:u64,mode:u32)->i64 {
    match p.binary_search_by(|&i|compare_key(keys[i as usize],key,mode)) {
        Ok(i)=>i as i64, Err(i)=> -1-i as i64
    }
}
