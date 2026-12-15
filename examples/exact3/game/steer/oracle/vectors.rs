use exact_game_steer::*;
fn main(){
    moves();
    std::panic::set_hook(Box::new(|_|{}));
    let inputs=include!(concat!(env!("S"),"/limits.rs"));
    let mut seed=93u32;
    for (s,r,h) in inputs.into_iter().chain([(0.,0.,1),(1.,1.,u32::MAX),(-1.,1.,2),(1.,-1.,2)])
        .chain((0..8).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(1.,1.,seed)})){
        let v=std::panic::catch_unwind(||Limits::new(s,r,h));
        let (code,dt)=match v{
            Ok(l)=>(0,l.dt().to_bits()),
            Err(e)=>{
                let text=e.downcast_ref::<String>().map(String::as_str).or_else(||e.downcast_ref::<&str>().copied()).unwrap();
                (if text.contains("max_speed"){1}else if text.contains("turn_rate"){2}else{assert!(text.contains("hz"));3},0)
            }
        };
        println!("st_case(s: {},r: {},h: {h},code: {code},dt: {dt})",s.to_bits(),r.to_bits());
    }
}
fn moves(){
    use exact_game_math::{Pose,Vec3};
    for (p,plane) in [None,Some(Plane::Xy),Some(Plane::Xz)].into_iter().enumerate(){
        for (x,y,z) in [(2.,1.,-0.5),(0.,0.,0.),(-1.,3.,1.)]{
            let l=Limits::new(4.,2.,10).with_plane(plane);
            let a=Pose::IDENTITY;
            let t=Vec3::new(x,y,z);
            let v=Vec3::new(-1.,2.,0.);
            let samples=[arrive(a,t,4.,0.,l),pursue(a,t,v,7,0.,l),evade(a,t,v,4.,7,l),wander(a,|i|[0x10462587u64,u64::MAX][i as usize],l),avoid(a,t,4.,7,l)];
            for (op,s) in samples.into_iter().enumerate(){
                let (d,q)=(s.velocity,s.facing);
                let mut bytes=Vec::new();
                for f in [x,y,z,d.x,d.y,d.z,q.x,q.y,q.z,q.w] {bytes.extend(f.to_le_bytes())}
                let lit=bytes.iter().map(|x|format!("\\x{x:02x}")).collect::<String>();
                println!("st_move(op: {op},p: {p},bytes: b\"{lit}\")");
            }
        }
    }
}
