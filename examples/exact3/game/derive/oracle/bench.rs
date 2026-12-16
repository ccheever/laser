// Same generated two-track Look as the vectors. Track::deadline runs
// on both sides. Include the slice packing and native ABI cost on K.
include!(concat!(env!("TMPDIR"),"/abi/derive.rs"));
use exact_game_core::{Track,Tick,Look};
use exact_game_derive::components;
use std::{hint::black_box, time::Instant,mem::size_of};
#[derive(Clone,PartialEq)]
struct Value { a:Track<f32>, b:Track<f32> }
components! { tracks:[Value(a,b)] }
fn sample(values:&[Value],k:bool)->(u128,u64) {
    let t=Instant::now();
    let mut hash=0u64;
    for i in 0..500000 {
        let v=black_box(&values[i%values.len()]);
        let got=if k {
            let a=v.a.deadline();
            let b=v.b.deadline();
            let r=gdr_deadline(&[a.map_or(0,|t|t.0),b.map_or(0,|t|t.0)],&[a.is_some() as u8,b.is_some() as u8]).unwrap();
            (r.present!=0).then_some(Tick(r.tick))
        } else { v.until() };
        hash=hash.rotate_left(1)^black_box(got.map_or(0,|t|t.0));
    }
    (t.elapsed().as_nanos(),hash)
}
fn main() {
    let mut values=Vec::new();
    for i in 0..1024u64 {
        let mut a=Track::constant(0.);
        a.start=Tick(i*103);
        let mut b=Track::constant(1.);
        b.start=Tick(if i%13==0 {u64::MAX}else{(1023-i)*107});
        b.ticks=2;
        values.push(Value{a,b});
    }
    println!("two-track until,500000 calls,input bytes,{},Rust result bytes,{},K result bytes,{},K argument arrays,18",size_of::<Value>()*values.len(),size_of::<Option<Tick>>(),size_of::<GdrDeadline>());
    println!("pair,rust_ns,k_ns,checksum");
    for i in 0..11 {
        let a=sample(&values,i%2==1);
        let b=sample(&values,i%2==0);
        assert_eq!(a.1,b.1);
        let (r,k)=if i%2==1 {(b,a)}else{(a,b)};
        println!("{i},{},{},{}",r.0,k.0,r.1);
    }
}
