mod held;
mod cold;
mod profile;mod registration;
mod predicates;
mod schema;mod authoring;
mod sweep;
mod owed;
mod request;
mod geometry;
mod rows;
mod wide;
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
    geometry::cases();request::cases();
    rows::cases();owed::cases();sweep::cases();schema::schemas();authoring::cases();predicates::cases();profile::cases();registration::cases();cold::cases();held::cases();
    wide::cases();
    batches();
    lanes_cases();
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
    let words;
    let dst=if matches!(op,1..=7|9..=19|30..=33|46|50){
        words=dst.iter().map(|&v|if f32::from_bits(v).is_nan(){0x7fc00000}else{v}).collect::<Vec<_>>();
        &words[..]
    }else{dst};
    println!("pc_vector(op: {op}, src: b\"{}\", status: {status}, expected: b\"{}\")",bytes(src),bytes(dst));
}
fn math_cases(){
    arithmetic::run();
    use exact_game_math::{Quat,Vec2,Vec3,Pose};
    let h=(1./60.)/4.;
    math::clamp_ordered(3.,-1.,2.);
    math::det_min(1.,-2.);
    let _=math::canonical_quat(Quat{x:f32::INFINITY,..Quat::IDENTITY});
    for (w,x,y,z) in [(0.,0.,0.6,-0.6),(0.,0.,-0.6,0.6),(0.,0.,0.,-0.6),
                      (-0.,0.,-0.,0.6),(0.,0.,0.,0.),(-0.,-0.,-0.,-0.),
                      (0.,-0.6,0.6,0.),(-0.6,0.6,0.,0.),(0.6,-0.6,0.,0.)] {
        let q=Quat{x,y,z,w};
        let _=math::canonical_quat(q);
        let _=math::check_pose(Pose{rotation:q,..Pose::IDENTITY});
    }
    for bits in [0x39ffffff,0x3a000000,0x3a000001]{
        for angle in [f32::from_bits(bits),-f32::from_bits(bits)]{
            math::rotation_about_axis(Vec3::Y,angle);
        }
    }
    let _=math::joint_coefficients(h,1.,0.25/h,1.);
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
    // The negative zero seed of Sum<f32> survives only if every addend is -0.
    for (dt,speed,spin,cores) in [
        (1.,-1.,0.,[(0.,-1.),(0.,-1.)]),
        (1.,0.,0.,[(0.,-1.),(0.,-1.)]),
        (2.,-3.,-0.,[(0.,-2.),(-0.,5.)]),
    ] {
        math::support_chord_error(dt,0.,speed,spin,cores);
    }
    let _=math::gravity_bucket(Vec3::X,Vec3::Y,0.);
}
fn lanes_cases(){
    use exact_game_physics_core::lanes::*;
    let bits=|f:F|f.0.map(f32::to_bits);
    let pack=|op,a:F,b:F,m:M,y:M|vector(op,&[bits(a),bits(b),m].concat(),0,&y);
    for v in SPECIAL{
        for w in SPECIAL.into_iter().filter(|w|!w.is_nan()){
            let (a,b)=(F::splat(v),F::splat(w));
            pack(44,a,b,[0;4],bits(up(a,b)));
            pack(45,a,b,[0;4],bits(low(a,b)));
            for m in [b.gt(a),a.gt(b)]{pack(43,b,a,m,bits(select(m,b,a)));}
        }
    }
    let m=mask(|k|k%2==0);
    let (a,b)=(F([1.,0.,6.,0.]),F([2.,0.,3.,0.]));
    pack(46,a,b,m,bits(a.div_on(m,b)));
    let b=F([3.,-2.,5.,1.]);
    pack(38,a,a,m,a.lt(a));
    pack(36,a,a,m,a.ge(a));
    pack(37,a,a,m,a.le(a));
    pack(35,a,a,m,a.gt(a));
    for (i,y) in [bits(a+b),bits(a-b),bits(a*b),bits(a/b),bits(-a),a.gt(b),a.ge(b),a.le(b),a.lt(b),a.eq(b),
        and(bits(a),bits(b)),or(bits(a),bits(b)),not(bits(a))].into_iter().enumerate(){
        pack(i as u32+30,a,b,m,y);
    }
    vector(47,&[1,0,1,0,0,0,0,0,0,0,0,0],0,&m);
    pack(48,a,b,m,bits(each(|i|a.0[i])));
    pack(49,a,b,m,bits(F::splat(1.)));
    let r=F([-10.,-7.,-2.,0.]);
    let cap=F::splat(3.);
    let held=F::splat(4.);
    let half=F::splat(0.5);
    let result=r.contact_bias(cap,held,half,half,ZERO,(ONE,m));
    vector(50,&[bits(r),bits(cap),bits(held),bits(half),bits(half),bits(ZERO),bits(ONE),m].concat(),0,&bits(result));
    for (x,y) in [(0f32,f32::MIN_POSITIVE),(1.,1.00001),(1.,2.)]{
        vector(51,&[x.to_bits(),y.to_bits()],0,&[u32::from(below(x,y)).wrapping_neg()]);
    }
}
fn capture_rows(n:usize,rows:&[[Option<usize>;2]]){
    let mut b=Batches::default();
    for reverse in [false,true]{
        let mut input:Vec<_>=rows.iter().copied().enumerate().collect();
        if reverse {input.reverse();}
        let mut src=vec![];
        for (id,ends) in &input{
            src.push(*id as u32);
            src.extend(ends.map(|x|x.map_or(u32::MAX,|v|v as u32)));
        }
        b.colour(n,input.into_iter());
        let mut dst=vec![b.len() as u32,b.work() as u32,(b.work()>>32) as u32];
        dst.extend(b.order().iter().map(|&v|v as u32));
        dst.push(0);
        for k in 0..b.len(){dst.push(dst.last().unwrap()+b.batch(k).len() as u32);}
        println!("pc_batch_test(held: {}, bodies: {n}, count: {}, rows: b\"{}\", expected: b\"{}\")",b.held_bytes(),rows.len(),bytes(&src),bytes(&dst));
    }
}
