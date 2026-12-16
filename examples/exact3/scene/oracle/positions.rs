#![allow(dead_code, unused_imports)]
use std::{io::Write,ops::{Deref,DerefMut}};
type Refused<T> = Result<T,String>;
include!(concat!(env!("TMPDIR"),"/orders.rs"));

#[derive(Clone,Copy)]
struct Entry(exact_scene::Entry);
impl Deref for Entry {
    type Target=exact_scene::Entry;
    fn deref(&self)->&Self::Target {&self.0}
}
impl DerefMut for Entry {
    fn deref_mut(&mut self)->&mut Self::Target {&mut self.0}
}
impl Entry { const BACK_GUARDED:u32=1<<31; }
include!(concat!(env!("RUST_TREE"),"/scene/src/presented_stack.rs"));

#[cfg(not(compare_stack))]
fn main(){
    let mut dst=std::fs::File::create("positions.bin").unwrap();
    let mut put=|x:u64|dst.write_all(&x.to_le_bytes()).unwrap();
    for visits in [(1..=8).collect::<Vec<_>>(),(1..=64).collect(),vec![],
                   vec![0,12,24,12,u64::MAX,0x100000001]] {
        let roots=std::collections::BTreeSet::from([1]);
        let stack=PresentedStack{route:1,visits:&visits,roots:&roots};
        let mut steps=0;
        let index=stack.index_counted(||steps+=1).unwrap();
        put(visits.len() as u64);
        for &v in &visits {put(v)}
        put(steps);
        for (i,&v) in visits.iter().chain([83,0,u64::MAX].iter()).enumerate() {
            let mut e=Entry(exact_scene::Entry::new(v,1,0,i as u32,0,1,0,0));
            if i>=visits.len(){e.presented_stack=7;}
            put(v); put(e.order as u64 | (e.presented_stack as u64)<<32);
            for active in [true,false] {
                for linear in [false,true] {
                    let mut work=0;
                    let got=if linear {
                        e.select_linear(active.then_some(stack),||work+=1).unwrap()
                    } else {e.select_indexed_counted(active.then_some(&index),||work+=1)};
                    put(got.order as u64 | (got.0.stack().unwrap_or(0) as u64)<<32);
                    put(work);
                }
            }
        }
    }
}

#[cfg(compare_stack)]
include!(concat!(env!("TMPDIR"), "/abi/scene.rs"));

#[cfg(compare_stack)]
fn main() {
    use std::time::Instant;
    let roots = std::collections::BTreeSet::from([1]);
    let mut checked = 0;
    for n in [5000u64, 20000, 80000] {
        let visits = (1..=n).map(|i| i*n).collect::<Vec<_>>();
        let mut slots = vec![0; visits.len()];
        let selected = PresentedStack { route: 9, visits: &visits, roots: &roots };
        let mut steps = 0;
        let start = Instant::now();
        let index = selected.index_counted(|| steps += 1).unwrap();
        let rust_time = start.elapsed();
        let start = Instant::now();
        let work = ffi::scene_positions(&visits, &mut slots).unwrap();
        let k_time = start.elapsed();
        assert_eq!(work, steps);
        println!("{n} strided visits indexed by Rust in {rust_time:?}, K in {k_time:?}");
        for &v in visits.iter().chain([0, n*n+1, u64::MAX].iter()) {
            let mut e = Entry(exact_scene::Entry::new(v,1,0,42,0,1,0,0));
            e.presented_stack = 7;
            let mut count = 0;
            let expected = e.select_indexed_counted(Some(&index), || count += 1);
            let mut comparisons = [0];
            let entry = e.order as u64 | (e.presented_stack as u64)<<32;
            let got = ffi::scene_present(&visits, &slots, selected.route, true, false,
                                         v, entry, &mut comparisons).unwrap();
            assert_eq!((got as u32, (got>>32) as u32, comparisons[0]),
                       (expected.order, expected.presented_stack, count), "n={n} visit={v}");
            checked += 1;
        }
    }
    println!("{checked} strided stack lookups and counts matched");
}
