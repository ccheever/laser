fn timed(ported:bool)->(u128,u64) {
    use GridLine::*;
    use std::{hint::black_box,time::Instant};
    let lines=[Auto,Span(1),Span(4),Span(32),Line(0),Line(1),Line(7),Line(33)];
    let rows=[[Auto,Auto],[Auto,Span(1)],[Span(1),Auto],[Auto,Span(2)]];
    let mut hash=0u64;
    let start=Instant::now();
    for i in 0..262144 {
        let c=black_box([lines[i%8],lines[(i/8)%8]]);
        let r=black_box(rows[(i/64)%4]);
        let n=black_box([1,4,16,32][(i/256)%4]);
        let result=if ported {candidate::parse_simple_placement(c,r,n)}
            else {parse_simple_placement(c,r,n)};
        let code=match result {
            Some(ColPlace::Auto(span))=>span,
            Some(ColPlace::Definite(a,b))=>64+a*64+b,
            None=>0,
        };
        hash=hash.wrapping_mul(37).wrapping_add(code as u64);
    }
    (start.elapsed().as_nanos(),hash)
}
pub(crate) fn benchmark() {
    if let Some(arm)=std::env::args().nth(2) {
        println!("{}",timed(arm=="k").1);
        return;
    }
    assert_eq!(timed(true).1,timed(false).1);
    println!("pair,first,iterations,rust_ns,k_ns,rust_control_ns,checksum");
    for i in 1..=15 {
        let k=i%2==0;
        let a=timed(k);
        let b=timed(!k);
        let control=timed(false);
        assert_eq!(a.1,b.1);
        assert_eq!(a.1,control.1);
        let (r,t,first)=if k {(b,a,"k")} else {(a,b,"rust")};
        println!("{i},{first},262144,{},{},{},{}",r.0,t.0,control.0,t.1);
    }
}
