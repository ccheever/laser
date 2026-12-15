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
    math_cases();
    admit();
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
fn err(e:StepError)->u32{
    match e{
        StepError::Invalid("nonfinite scalar")=>1,
        StepError::Invalid("quaternion")=>2,
        StepError::Invalid("joint")=>3,
        StepError::Invalid("joint coefficients")=>4,
        StepError::Invalid("inverse cell width")=>5,
        StepError::Overflow("gravity bucket")=>6,
        StepError::SubnormalEnvironment=>7,
        _=>panic!("unexpected error {e:?}"),
    }
}
fn bytes(words:&[u32])->String{
    words.iter().flat_map(|w|w.to_le_bytes()).map(|b|format!("\\x{b:02x}")).collect()
}
fn vector(op:u32,src:&[u32],status:u32,dst:&[u32]){
    println!("pc_vector(op: {op}, src: b\"{}\", status: {status}, expected: b\"{}\")",bytes(src),bytes(dst));
}
fn math_cases(){
    arithmetic::run();
    use exact_game_math::{Quat,Vec2,Vec3,Pose};
    let h=(1./60.)/4.;
    for (length,freq,damp) in [(1.,20.,0.),(0.,0.,0.),(-1.,30.,1.),(1.,90.,0.),
        (f32::NAN,0.,1.),(1.,1.,f32::INFINITY),(1.,1.,f32::MAX)]{
        let _=math::joint_coefficients(h,length,freq,damp);
    }
    for angle in [0.,0.00048828125,-0.45,1.,1000000.]{
        let q=math::rotation_about_axis(Vec3::Y,angle);
        let _=math::check_pose(Pose{rotation:q,..Pose::IDENTITY});
        let _=math::canonical_quat(Quat{x:-1.,y:-0.,z:angle,w:0.});
        math::orthonormal(q);
        math::orthonormal(Quat{x:angle,y:3.,z:1.,w:-0.});
        math::tangent_2d(Vec2::new(angle,0.));
        math::support_chord_error(h,2.,4.,angle,[(0.5,2.),(1.,3.)]);
    }
    let _=math::gravity_bucket(Vec3::X,Vec3::Y,0.);
}
