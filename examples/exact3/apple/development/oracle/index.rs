include!(env!("BINDINGS"));
use std::collections::BTreeMap;
fn main() {
    let mut index = call_index::host::Session::new(1).unwrap();
    let mut seed = 593u64;
    let mut checked = 0;
    for round in 0..1000 {
        index.create(0).unwrap();
        let mut expected = BTreeMap::new();
        for i in 0..1000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = match round%5 {
                0 => i, 1 => u64::MAX-i, 2 => seed>>56,
                _ if i%11==0 => 0, _ if i%11==1 => u64::MAX, _ => seed
            };
            let insert = seed&2==0;
            let next=expected.len() as u32+1;
            if insert { expected.entry(key).or_insert(next); }
            let actual=index.slot(0,key,insert).unwrap();
            assert_eq!(actual,expected.get(&key).copied().unwrap_or(0),"{round} {i} {key}");
            if i%100==99 {
                let mut order=vec![0;expected.len()];
                assert!(index.ordered(0,&mut order).unwrap());
                assert!(order.iter().eq(expected.values()),"{round} {i}");
            }
            checked+=1;
        }
        index.destroy(0).unwrap();
    }
    println!("{checked}");
}
