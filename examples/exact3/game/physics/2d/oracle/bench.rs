// Same sealed-shape validation, source table and storage live outside the timer.
use std::hint::black_box;
use std::time::Instant;
fn main() {
    let points=[vec![V::new(-0.2,-0.2),V::new(0.2,-0.2),V::new(0.2,0.2),V::new(-0.2,0.2)]];
    let words: Vec<_>=points[0].iter().flat_map(|v|[v.x.to_bits(),v.y.to_bits()]).collect();
    let run=|k:bool|{
        let t=Instant::now();
        for _ in 0..200_000 {
            if k {
                assert_eq!(p2_bridge::p2_validate(black_box(&words),false).unwrap(),0);
            } else {
                geometry::benchmark(black_box(&points));
            }
        }
        t.elapsed().as_nanos()
    };
    println!("topology square, 200000 validations per arm, nanoseconds, Rust K Rust-repeat");
    for i in 0..10 {
        let (r,k)=if i%2==0 {(run(false),run(true))} else {let k=run(true);(run(false),k)};
        if i!=0 {println!("{r} {k} {}",run(false));}
    }
}
