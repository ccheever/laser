use std::{hint::black_box,time::Instant};
mod k {include!("origin.rs");}
include!("evaluate.rs");
fn sample(arm:bool)->(u128,usize){
    let start=Instant::now();
    let mut total=0;
    for j in 0..1_000_000usize {
        let n=black_box(j);
        let (a,b,c,d)=(n&1,n&2,n&4,n&8!=0);
        let pass=if arm {k::ses_origin_drained(a as u64,b as u64,c as u64,d).unwrap()}
            else {evaluate(a,b,c,d)};
        total+=black_box(pass) as usize;
    }
    (start.elapsed().as_nanos(),total)
}
fn main(){
    for i in 0..11{
        let k=i%2!=0;
        let a=sample(k);
        let b=sample(!k);
        assert_eq!(a.1,b.1);
        assert_eq!(a.1,62500);
        let (rust,laser)=if k{(b.0,a.0)}else{(a.0,b.0)};
        println!("{i},{k},{rust},{laser},{}",a.1)
    }
}
