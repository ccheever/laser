mod tables;
mod vocab;
mod numbers;
mod core;
use exact_schema as r;
mod k { include!(concat!(env!("S"),"/native/schema.rs")); }
fn random(seed:&mut u32) -> u32 {
    *seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn main() {
    let mut seed=0x5ce2a;
    for i in 0..4096 {
        let (t,a,c)=if i<216 {(i/36,i/6%6,i%6)} else {(random(&mut seed),random(&mut seed),random(&mut seed)%4)};
        assert_eq!(k::sc_is_alert(t,a,c).unwrap(),r::confirmation::is_alert(t as _,a as _,c as _));
    }
    println!("alert 4096");
    core::check(&mut seed);
    numbers::check(&mut seed);
    vocab::check(); tables::check();
}
