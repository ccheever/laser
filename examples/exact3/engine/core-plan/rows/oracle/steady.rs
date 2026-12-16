use std::hint::black_box;
include!("original.rs");
mod native { include!("abi/rows.rs"); }

type Run = (usize,usize,usize);
fn cases() -> Vec<Vec<Run>> {
    let (lists,walk)=include!("walk.rs");
    let mut cases = vec![vec![],vec![(0,0,0)],vec![(3,0,3),(0,3,1),(1,4,1)],
                         vec![(3,0,1),(1,1,1),(5,2,1)],vec![(2,0,1),(2,1,2)]];
    let mut prev=lists[0];
    for next in walk {
        let list=lists[next];
        let mut runs=Vec::new();
        for (i,key) in list.iter().enumerate() {
            let nth=list[..i].iter().filter(|x| *x==key).count();
            if let Some((j,_))=prev.iter().enumerate().filter(|(_,x)| *x==key).nth(nth) {
                runs.push((j,i,1));
            }
        }
        cases.push(runs);
        prev=list;
    }
    let mut seed=0x9ee137au32;
    for len in 1..=24 {
        let mut random=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed>>11) as usize};
        let mut runs=Vec::new();
        let mut n=0;
        for i in 0..len {
            let width=1+random()%8;
            runs.push((10*i,n,width));
            n+=width;
        }
        for i in 0..len { let j=random()%len; let a=runs[i].0; runs[i].0=runs[j].0; runs[j].0=a; }
        cases.push(runs);
    }
    cases
}
fn main(){
    let mode=std::env::args().nth(1).unwrap();
    let cases=cases();
    let words:Vec<Vec<_>>=cases.iter().map(|r| r.iter().flat_map(|&(a,b,c)|[a as u64,b as u64,c as u64]).collect()).collect();
    if mode=="vectors" {
        for (r,w) in cases.iter().zip(&words){
            let want:Vec<_>=steady_runs(r).into_iter().map(u8::from).collect();
            let mut actual=vec![7;r.len()];
            assert_eq!(native::cp_rows_steady(w,&mut actual), Ok(0));
            assert_eq!(want,actual);
            println!("{w:?}\t{want:?}");
        }
        return
    }
    let start=std::time::Instant::now();
    let mut checksum=0u64;
    let mut calls=0;
    for _ in 0..4000 {
        for (r,w) in cases.iter().zip(&words){
            let flags=if mode=="rust" {steady_runs(black_box(r)).into_iter().map(u8::from).collect::<Vec<_>>()}
            else {let mut f=vec![0;r.len()];assert_eq!(native::cp_rows_steady(black_box(w),&mut f),Ok(0));f};
            for x in flags { checksum=checksum.wrapping_mul(31).wrapping_add(x.into()); }
            calls+=1;
        }
    }
    println!("{} {checksum} {calls}",start.elapsed().as_nanos());
}
