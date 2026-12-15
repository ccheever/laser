include!(concat!(env!("K_ABI"), "/wire.rs"));
use exact_engine_wire::*;
fn main() {
    let b=DecodeBudget::default();
    let mut seed=719u64;
    for i in 0..10000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let rem=[0,1,64,usize::MAX,(seed>>32) as usize%10000][i%5];
        let n=[64,4096,1<<30,usize::MAX,seed as usize%500000][i/5%5];
        let r=ffi::wire_check(3,n as u64,rem as u64,b.max_alloc_bytes as u64).unwrap();
        match b.check_alloc(n,rem) {
            Ok(())=>assert_eq!(r.code,0),
            Err(e)=>assert_eq!((r.code,r.value,r.limit),(3,e.value as u64,e.limit as u64)),
        }
    }
    println!("10000 allocation checks matched");
}
