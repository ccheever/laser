use exact_game_core::*;
use exact_game_core::data::encode;
include!("pagehash_def.rs");

fn sample<T: PagedResource>(slot:&T) {
    for cached in [false,true] { println!("{}",slot.paged_hash(cached)); }
}

fn main() {
    let mut map=Map{values:PagedMap::new()};
    let mut vector=Values{values:PagedVec::new()};
    let mut input=vec![0u64,1,2,3,u32::MAX as u64,0x80000000,7,4096];
    for i in 0..80u32 {
        let key = match i {0=>i32::MIN, 1=>i32::MAX, 2=>-700, 3=>0, 4=>90,
            79=>-700, _=>(i as i32*97%211)-105};
        let value=i.wrapping_mul(123456789);
        input.extend([key as u32 as u64,value as u64]);
    }
    for i in &input { eprintln!("{i}"); }
    for &v in &input[..8] {
        sample(&scalar::Value(v as u32));
        sample(&record::value(v as u32));
    }
    for (i,pair) in input[8..].chunks_exact(2).enumerate() {
        if i%16==0 { sample(&map); sample(&vector); }
        map.values.insert(pair[0] as i32,pair[1] as u32);
        vector.values.push(pair[1] as u32);
    }
    sample(&map); sample(&vector);
    map.values.remove(&-700);
    sample(&map);
    let mut hash=data::Hasher::new();
    hash.bytes(&[0]);
    println!("{}",hash.finish());
}
