mod k { include!(concat!(env!("S"),"/out/ce.rs")); }
use exact_core_eval::strings;
fn random(seed:&mut u64)->u32 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed>>32) as u32
}
fn main(){
    let mut seed=41;
    for _ in 0..4096 {
        let mut word=|| (0..random(&mut seed)%16).map(|_| char::from_u32(random(&mut seed)%0x110000).unwrap_or('x')).collect::<String>();
        let (a,b)=(word(),word());
        assert_eq!(k::ce_order(a.as_bytes(),b.as_bytes()).unwrap(),strings::order(&a,&b) as i32);
    }
    println!("4096 order pairs");
}
