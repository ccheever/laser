use std::hint::black_box;
use std::time::Instant;
use exact_engine_api::{ArmedDeadline, Cause, ClockFiring, Deadline, Event, Turn, Verdict, reply_authority::ReplyEpoch};
use exact_session::cli;
mod k {include!("commands.rs");}
include!("time.rs");
include!("turn.rs");

fn sample(f:fn(&[Turn])->f64,turns:&[Turn],n:usize)->(u128,f64){
    let start=Instant::now();
    let mut sum=0.;
    for _ in 0..n {sum+=black_box(f(black_box(turns)))}
    (start.elapsed().as_nanos(),sum)
}
fn main(){
    let turns:Vec<_>=include!("walk.rs").into_iter().map(|(k,v,x)|turn(k,v,x)).collect();
    for i in 0..=10 {
        let n=200000;
        let rust=||sample(cli::clock_time,&turns,n);
        let laser=||sample(clock_time,&turns,n);
        let (a,b)=if i%2==0{(rust(),laser())}else{let b=laser();(rust(),b)};
        let c=rust();
        assert_eq!(a.1,b.1);
        assert_eq!(a.1,c.1);
        if i!=0 {println!("{} {} {} {} {} {} {}",n,turns.len(),std::mem::size_of_val(turns.as_slice()),a.0,b.0,c.0,a.1)}
    }
}
