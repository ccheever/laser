use exact_game_physics_core::*;
fn charge(l: &Limits, used:u64, n:u64, width:u64) -> Result<u64,StepError> {
    let result=l.scratch_bytes(used,n,width);
    let (code,size)=match &result {
        Ok(t)=>(0,*t),
        Err(StepError::Capacity{field:"max_scratch_bytes",required,limit})=>{
            assert_eq!(*limit,l.max_scratch_bytes as u64);
            (2,*required)
        },
        Err(StepError::Overflow("scratch bytes"))=>(1,73),
        _=>panic!("{result:?}"),
    };
    println!("pc_charge_test(limit: {}, used: {used}, n: {n}, width: {width}, code: {code}, size: {size})",l.max_scratch_bytes);
    result
}
include!(concat!(env!("S"),"/fixtures.rs"));
fn main(){
    seeded_counts_refuse_fixed_width_overflow_before_capacity_comparisons();
    let mut seed=47u64;
    for n in [0,1,2,3,31,1000,u32::MAX as u64,u64::MAX] {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let l=Limits{max_scratch_bytes:seed as u32,..Default::default()};
        for (used,width) in [(0,0),(u64::MAX,0),(seed>>32,11),(2,seed)]{
            let _=charge(&l,used,n,width);
        }
    }
}
