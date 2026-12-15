use std::{hint::black_box, time::Instant};
#[path = "abi/publish.rs"]
mod k;
const COUNT: u64 = 250_000;

fn run(k_path: bool) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0;
    for i in 1..=COUNT {
        let a = black_box(Acknowledgement {
            session: if i%4 == 2 { 2 } else { 1 },
            generation: 1,
            revision: match i%4 { 0=>i, 1=>i+1, _=>i+2 },
        });
        let (result, base, flight) = if k_path {
            let mut h = [1,1,i+1,i,i+1,0];
            let result = k::ce_publish_ack(&mut h,a.session,a.generation,a.revision).unwrap();
            let n=a.revision;
            let error=match result {
                0=>Ok(()),
                1=>Err(String::from("an acknowledgement from another session; restart that consumer")),
                2=>Err(format!("revision {n} was not published since the acknowledged one; acknowledge the revision presented")),
                _=>unreachable!(),
            };
            (error,h[3],h[4])
        } else {
            let mut p = Publisher {session:1,generation:1,acknowledged:i,flight:Some(i+1)};
            let result = p.acknowledge(&a);
            (result,p.acknowledged,p.flight.unwrap_or_default())
        };
        sum += black_box(base*3 + flight + black_box(&result).as_ref().err().map_or(0,|e|e.len() as u64));
    }
    (start.elapsed().as_nanos(),sum)
}
fn main() {
    println!("bytes {} {}",std::mem::size_of::<Publisher>(),std::mem::size_of::<[u64;6]>());
    for i in 0..16 {
        let a = run(i%2==1);
        let b = run(i%2==0);
        let c = run(false);
        assert_eq!(a.1,b.1);
        assert_eq!(a.1,c.1);
        let (rust,k)=if i%2==0 {(a,b)} else {(b,a)};
        println!("{COUNT} {} {} {} {}",rust.0,k.0,c.0,a.1);
    }
}
