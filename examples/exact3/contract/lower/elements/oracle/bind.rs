use std::collections::BTreeMap;
#[derive(Clone, Copy, PartialEq)]
enum BindingKind { Prop, Style }
#[derive(Clone)]
struct Row { kind: BindingKind, id: u16, index: u32 }
struct Owner { authored_choices: Option<()> }
impl Owner {
    fn select(&self, keys: &[u32]) -> Vec<(u32,bool)> {
        let mut bindings: Vec<_> = keys.iter().enumerate().map(|(i,k)| Row{
            kind: if *k>>16==1 {BindingKind::Style} else {BindingKind::Prop},
            id: *k as u16, index: i as u32
        }).collect();
        let mut origins=Some((0..keys.len() as u32).collect::<Vec<_>>());
        // REFERENCE
        bindings.iter().zip(origins.unwrap()).map(|(r,i)|{
            assert_eq!(r.index,i);
            (i,r.kind==BindingKind::Style && competing.contains(&r.id))
        }).collect()
    }
}
fn inputs() -> Vec<Vec<u32>> {
    let mut cases=vec![vec![],vec![0],vec![131071],vec![1,1,1],vec![65536,0,65536,0,1,65536,1]];
    let mut seed=0x5a17u32;
    for len in 1..=48 {
        cases.push((0..len).map(|_|{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed>>28)|((seed>>7)&65536)
        }).collect());
    }
    cases
}
#[cfg(not(bench))]
fn main() {
    for keys in inputs() {
        for active in [true,false] {
            let rows=Owner{authored_choices:active.then_some(())}.select(&keys);
            println!("{active}\t{keys:?}\t{:?}\t{:?}",rows.iter().map(|r| r.0).collect::<Vec<_>>(),
                rows.iter().map(|r|u32::from(r.1)).collect::<Vec<_>>());
        }
    }
}
#[cfg(bench)]
include!("abi/elements.rs");
#[cfg(bench)]
fn main() {
    let cases=inputs();
    let run=|native:bool| {
        let start=std::time::Instant::now();
        let mut sum=0u64;
        for _ in 0..400 {
            for keys in &cases {
                let keys=std::hint::black_box(keys);
                let result = if native {
                    Owner{authored_choices:Some(())}.select(keys)
                } else {
                    let mut index=vec![0;keys.len()];
                    let mut conflicts=vec![0;keys.len()];
                    let n=cl_elements_bindings(keys,true,&mut index,&mut conflicts).unwrap() as usize;
                    index[..n].iter().zip(&conflicts).map(|(&i,&c)|(i,c!=0)).collect()
                };
                for (id,conflict) in result {
                    sum=sum.wrapping_mul(31).wrapping_add(2*id as u64 + conflict as u64);
                }
            }
        }
        (start.elapsed().as_nanos(),sum)
    };
    assert_eq!(run(false).1,run(true).1);
    for i in 0..9 {
        let a=run(i%2==0);
        let b=run(i%2!=0);
        assert_eq!(a.1,b.1);
        let (r,k)=if i%2==0 {(a,b)} else {(b,a)};
        println!("{}\t{}\t{}",r.0,k.0,r.1);
    }
}
