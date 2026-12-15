use std::{hint::black_box, time::Instant};
mod k { include!(env!("IOS_ABI")); }
fn sample(side: &str) -> (u128,usize) {
    let times=timings();
    let start=Instant::now();
    let mut n=0;
    for _ in 0..40000 {
        for &(idle,now) in black_box(times.as_slice()) {
            let (idle,now)=black_box((idle,now));
            n+=black_box(if side=="k" {
                k::ios_expired(idle,now).unwrap()
            } else {
                Pool::expired(&Row{idle},now)
            }) as usize;
        }
    }
    (start.elapsed().as_nanos(),n)
}
fn main(){
    let mode=std::env::args().nth(1).unwrap();
    if mode!="paired" { println!("{:?}",sample(&mode)); return }
    for i in 0..10 {
        let (a,b)=if i%2==0 {("rust","k")} else {("k","rust")};
        let x=sample(a);
        let y=sample(b);
        assert_eq!(x.1,y.1);
        println!("{a} {} {b} {} hits {}",x.0,y.0,x.1);
    }
}
