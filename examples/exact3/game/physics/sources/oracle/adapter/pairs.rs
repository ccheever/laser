fn encoded(k:EntityKey)->u64{(u64::from(k.index)<<32)|u64::from(k.generation)}
fn pair_keys(p:Pair)->[u64;2]{[encoded(p.low),encoded(p.high)]}
fn pair_row<T>(rows:&[T],p:Pair,get:impl Fn(&T)->Pair)->usize{
    let keys:Vec<_>=rows.iter().flat_map(|r|pair_keys(get(r))).collect();
    ps::ps_pair_index(&keys,encoded(p.low),encoded(p.high)).unwrap() as usize
}
fn order_rows<T>(rows:&mut [T],get:impl Fn(&T)->[u64;2]){
    let mut keys:Vec<_>=rows.iter().flat_map(get).collect();
    let mut swaps=vec![0;rows.len()];
    ps::ps_pair_swaps(&mut keys,&mut swaps).unwrap();
    for (i,j) in swaps.into_iter().enumerate(){rows[j as usize..=i].rotate_right(1);}
}
