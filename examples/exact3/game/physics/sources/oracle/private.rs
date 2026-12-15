// Appended as a separate test module in the scratch reference. Private
// constructors and counters come from the original module.
use super::*;
use std::fmt::Write;

#[test]
fn harvest_private() {
    let mut text = String::new();
    let mut seed = 17u32;
    let mut cases = Vec::new();
    for x in [i32::MIN,-8193,-8192,-4097,-4096,-1,0,1,4095,4096,8191,8192,i32::MAX] {
        for y in [-4097,0,4096] {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            for ord in [PartFeature::FACE, (x as u32 & 8191)<<13 | (y as u32&8191), seed&0x7fffffff] {
                let f=FarFeature::of(Part::cell([x,y]),ord);
                let [a,b]=f.map_or([0,0],|f|f.block);
                cases.push(format!("\tif not ps_check_feature(x: {x}, y: {y}, ord: {ord}, expected: {}, a: {a}, b: {b}): return false",f.is_some()));
            }
        }
    }
    for (i,group) in cases.chunks(16).enumerate(){
        writeln!(text,"pub fn test_ps_feature_{i}() -> bool:").unwrap();
        for check in group {writeln!(text,"{check}").unwrap();}
        writeln!(text,"\treturn true").unwrap();
    }
    let owner = Entity{index:5,generation:2};
    let f = |x|FarFeature{block:[x,0],ordinal:1};
    let mut map=PagedMap::default();
    for (x,index) in [(1,0),(2,1),(3,5)] {map.insert(f(x),Slot{index,users:1});}
    for (i,(first,last,key)) in [(0,2,4),(0,1,4),(2,2,4),(5,5,4),(6,5,1),(6,5,4),(u32::MAX,u32::MAX,4),(u32::MAX-1,u32::MAX-2,4)].into_iter().enumerate() {
        let mut numbers=Numbers::new(first);
        let result=numbers.assign(&map,f(key),last,owner).map_or(1u64<<32,u64::from);
        writeln!(text,"pub fn test_ps_assign_{i}() -> bool:\n\treturn ps_check_assign(first: {first}, last: {last}, key: {key}, expected: {result}, next: {}, high: {}, added: {})",numbers.next,numbers.high,numbers.added.len()).unwrap();
    }
    use crate::Scratch;
    use exact_game_physics_core::{Limits,StepError};
    for (i,(limit,used,count,stride)) in [(0,0,0,1),(1,0,1,1),(2,1,1,2),(2048,0,2,1024),(2047,0,2,1024),(4096,4096,0,u64::MAX),(4096,1,u64::MAX,1),(4096,0,u64::MAX,2),(u32::MAX,0,1,u32::MAX as u64)].into_iter().enumerate(){
        let mut s=Scratch::default();
        s.reset(Limits{max_scratch_bytes:limit,..Default::default()});
        s.add(used,1).unwrap();
        let (status,needed)=match s.add(count,stride){
            Ok(())=>(0,s.used()),
            Err(StepError::Overflow(_))=>(1,0),
            Err(StepError::Capacity{required,..})=>(2,required),
            _=>unreachable!()
        };
        writeln!(text,"pub fn test_ps_scratch_{i}() -> bool:\n\treturn ps_check_scratch(limit: {limit}, used: {used}, count: {count}, stride: {stride}, status: {status}, needed: {needed}, after: {})",s.used()).unwrap();
    }
    std::fs::write(std::env::var_os("PS_PRIVATE").unwrap(),text).unwrap();
}
