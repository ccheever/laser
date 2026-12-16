use exact_game_math::floor;
include!(concat!(env!("S"),"/wrap.rs"));
use exact_game_steer::*;
mod look_tie;
fn main(){
    look_tie::look_tie();
    format_vectors();
    tick_cases();
    for v in [0u64,0x266073a91a09ee08,u64::MAX] {
        println!("st_print_case(value: {v},text: b\"{v:#018x}\\x0a\")");
    }
    receipt::cases();
    for (slot,arity,code) in include!(concat!(env!("S"),"/diagnostics.rs")) {
        println!("st_diagnostic(slot: {slot},arity: {arity})=={code}");
    }
    moves();
    look::cases();
    // The goal is perpendicular to identity's forward vector. Exercise the
    // exact quarter-turn and one binary32 step on each side.
    for rate in [0x3fc90fda,0x3fc90fdb,0x3fc90fdc] {
        use exact_game_math::{Pose,Vec3};
        let l=Limits::new(4.,f32::from_bits(rate),1);
        // In XY identity points east. The exact limit must preserve the
        // requested +Y vector instead of rebuilding it through sin/cos.
        let s=arrive(Pose::IDENTITY,Vec3::Y,4.,0.,l.with_plane(Some(Plane::Xy)));
        let (d,q)=(s.velocity,s.facing);
        let lit=[0.,1.,0.,d.x,d.y,d.z,q.x,q.y,q.z,q.w].into_iter().flat_map(f32::to_le_bytes).map(|x|format!("\\x{x:02x}")).collect::<String>();
        println!("st_rate_case(op: 0,p: 1,bytes: b\"{lit}\",roll: 0,rate: {rate},hz: 1)");
        for (x,y) in [(1.,0.),(0.,1.),(-1.,0.),(3.,0.)] {
            let a=Pose::IDENTITY;
            let t=Vec3::new(x,y,0.);
            let v=Vec3::new(-1.,2.,0.);
            for (op,s) in [arrive(a,t,4.,0.,l),pursue(a,t,v,7,0.,l),evade(a,t,v,4.,7,l)].into_iter().enumerate() {
                let (d,q)=(s.velocity,s.facing);
                let lit=[x,y,0.,d.x,d.y,d.z,q.x,q.y,q.z,q.w].into_iter().flat_map(f32::to_le_bytes).map(|x|format!("\\x{x:02x}")).collect::<String>();
                println!("st_rate_case(op: {op},p: 0,bytes: b\"{lit}\",roll: 0,rate: {rate},hz: 1)");
            }
        }
    }
    for roll in [0x1fffe00000000000_u64,0x613456789abcdef0,0xd555555555555555] {
        let s=wander(exact_game_math::Pose::IDENTITY,|i|if i==0 {0} else {roll},Limits::new(4.,2.,10));
        let (d,q)=(s.velocity,s.facing);
        let lit=[0.,0.,0.,d.x,d.y,d.z,q.x,q.y,q.z,q.w].into_iter().flat_map(f32::to_le_bytes).map(|x|format!("\\x{x:02x}")).collect::<String>();
        println!("st_roll_case(op: 3,p: 0,bytes: b\"{lit}\",roll: {roll})");
    }
    for bits in [0x80000000,0x40490fda,0x40490fdb,0x40490fdc,0xc0490fdb,0x40c90fda,0x40c90fdb,0x4116cbe3,0x4116cbe4,0x4116cbe5,0xc116cbe4,0x41200000,0xc1200000] {
        println!("f32_to_bits(st_wrap(f32_from_bits({bits})))=={}",wrap_angle(f32::from_bits(bits)).to_bits());
    }
    blends();
    school::cases();
    std::panic::set_hook(Box::new(|_|{}));
    refusals();
    let inputs=include!(concat!(env!("S"),"/limits.rs"));
    let mut seed=93u32;
    for (s,r,h) in inputs.into_iter().chain([(0.,0.,1),(1.,1.,16_777_217),(1.,1.,3),(1.,1.,u32::MAX),(-1.,1.,2),(1.,-1.,2)])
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
mod look {
    use exact_game_math::{asin,atan2,Vec3,Quat};
    use exact_game_core::data::refusal::clamp_f32;
    include!(concat!(env!("S"),"/look.rs"));
    pub fn cases(){
        for bits in [0x358637bc,0x358637bd,0x358637be] {
            let x=f32::from_bits(bits);
            if bits==0x358637bd {assert_eq!((x*x).to_bits(),1e-12f32.to_bits());}
            for (v,prev) in [(Vec3::Y,Vec3::new(x,1.,0.)),(Vec3::new(x,1.,0.),Vec3::Z)] {
                let q=look_3d(v,prev);
                let bytes=[v.x,v.y,v.z,prev.x,prev.y,prev.z,q.x,q.y,q.z,q.w].into_iter()
                    .flat_map(f32::to_le_bytes).map(|x|format!("\\x{x:02x}")).collect::<String>();
                println!("st_look_case(b\"{bytes}\")");
            }
        }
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
mod school {
    use super::*;
    use exact_game_core::{Entity, Game, Identity, Input, Registration, Sim, Transform, World};
    use exact_game_math::{Vec3,Pose,Quat};
    use exact_game_spatial::{self as spatial, Extent, Filter, Grid, Layers};
    fn pose(translation:Vec3,rotation:Quat)->Pose { Pose{translation,rotation,scale:Vec3::ONE} }
    use exact_game_math::{sin_cos,sqrt};
    mod coincidence {
        use super::*;
        include!(concat!(env!("S"),"/coincident.rs"));
        pub fn cases() {
            for (a,b) in [(1,2),(2,1),(7,99)] {
                for (p,plane) in [None,Some(Plane::Xy),Some(Plane::Xz)].into_iter().enumerate() {
                    let v=coincident_dir(Entity{index:a,generation:3},Entity{index:b,generation:3},plane);
                    println!("st_coincidence(a: {},b: {},p: {p},x: {},y: {},z: {})",((a as u64)<<32)|3,((b as u64)<<32)|3,v.x.to_bits(),v.y.to_bits(),v.z.to_bits());
                }
            }
        }
    }
    include!(concat!(env!("S"),"/filter_school.rs"));
    pub fn cases(){
        coincidence::cases();
        let mut sim=Sim::new::<FilterSchool>((),1,Identity::default()).unwrap();
        let all:Vec<(Entity,Pose)>=sim.world().query::<&Transform>().iter().map(|(e,t)|(e,t.0)).collect();
        let limits=Limits::new(5.,4.,60).in_plane(Plane::Xy);
        for (b,c) in [(1,2),(2,1)]{
            for (sep,ali,coh) in [(10.,2.,1.),(1.,0.,0.),(0.,3.,0.),(0.,0.,1.)] {
                let rule=SchoolRule::new(5.,1,limits).with_separation(1.5,sep).with_weights(sep,ali,coh).with_filter(Filter::layers(1).except(all[b].0));
                let mut out=[Steer::ZERO];
                sim.edit(|w|school_each(&spatial::of(w),&[all[0].0],&rule,&mut out));
                let t=all[c].1.translation;
                let r=all[c].1.rotation;
                let (d,q)=(out[0].velocity,out[0].facing);
                let a=[t.x,t.y,t.z,r.x,r.y,r.z,r.w,sep,ali,coh,d.x,d.y,d.z,q.x,q.y,q.z,q.w];
                let lit=a.into_iter().flat_map(f32::to_le_bytes).map(|x|format!("\\x{x:02x}")).collect::<String>();
                println!("st_school_case(bytes: b\"{lit}\")");
            }
        }
    }
}
fn blends(){
    use exact_game_math::{Pose,Vec3,Quat};
    let l=Limits::new(4.,2.,10).in_plane(Plane::Xy);
    for (x,y) in [(1.,2.),(0.,0.),(3.,-3.)]{
        let a=Steer::new(Vec3::new(x,0.,0.),Quat::IDENTITY);
        let b=Steer::new(Vec3::new(0.,y,0.),Quat::IDENTITY);
        for (w,z) in [(0.,0.),(1.,0.),(0.,1.),(1.,3.),(f32::MAX,f32::MAX)] {
            for (priority,s) in [(true,blend_priority(Pose::IDENTITY,&[a,b],w,l)),(false,blend_weighted(Pose::IDENTITY,&[(a,w),(b,z)],l))] {
                let (d,q)=(s.velocity,s.facing);
                let lit=[x,y,w,z,d.x,d.y,d.z,q.x,q.y,q.z,q.w].into_iter().flat_map(f32::to_le_bytes).map(|x|format!("\\x{x:02x}")).collect::<String>();
                println!("st_blend_case(priority: {priority},bytes: b\"{lit}\")");
            }
        }
    }
    for r in [0.,0.5,1.,2.,10.]{
        let (_,i)=follow(Pose::IDENTITY,&[Vec3::ZERO,Vec3::X,Vec3::Y*2.,Vec3::Z],0,r,0.,l);
        println!("st_path_case(r: {},expected: {i})",r.to_bits())
    }
}
fn refusals(){
    use exact_game_math::{Pose,Quat,Vec3};
    let l=Limits::new(4.,2.,10);
    let refused=|bad:bool,code:u32|if bad{code}else{0};
    for v in [f32::NAN,f32::INFINITY,-1.,0.,1.,1.0002]{
        let bad=std::panic::catch_unwind(||seek(Pose::IDENTITY,Vec3::new(v,0.,0.),0.,l)).is_err();
        println!("st_vector(x: {},y: 0,z: 0)=={}",v.to_bits(),refused(bad,341));
        let bad=std::panic::catch_unwind(||seek(Pose::IDENTITY,Vec3::ZERO,v,l)).is_err();
        println!("st_scalar(x: {})=={}",v.to_bits(),refused(bad,342));
        let bad=std::panic::catch_unwind(||seek(Pose{rotation:Quat{w:v,..Quat::IDENTITY},..Pose::IDENTITY},Vec3::ZERO,0.,l)).is_err();
        println!("st_rotation(x: 0,y: 0,z: 0,w: {})=={}",v.to_bits(),refused(bad,344));
        if v>=0. && v.is_finite() {
            let bad=std::panic::catch_unwind(||arrive(Pose::IDENTITY,Vec3::X,v,1.,l)).is_err();
            println!("st_radial(slow: {},reached: 1065353216)=={}",v.to_bits(),refused(bad,345));
        }
    }
    for (n,i) in [(0,0),(1,0),(1,1),(2,1)] {
        let bad=std::panic::catch_unwind(||follow(Pose::IDENTITY,&[Vec3::X,Vec3::Y][..n],i,0.,0.,l)).is_err();
        println!("st_cursor(n: {n},index: {i})=={}",refused(bad,if n==0{346}else{347}));
    }
}
mod receipt {
    use exact_game_core::data::refusal::{Argument,Refusal};
    include!(concat!(env!("S"),"/receipt_fixture.rs"));
    fn args(r:&Refusal,v:&mut Vec<u8>){
        v.push(if v.is_empty(){0}else{5});
        v.extend_from_slice(r.code.as_bytes());
        for a in &r.arguments{
            let (tag,n)=match a{
                Argument::Unsigned(x)=>(1,*x),
                Argument::Float(x)=>(2,*x as u64),
                Argument::Float64(x)=>(7,*x),
                Argument::Text(s)=>(3,s.len() as u64),
                Argument::Nested(r)=>{args(r,v);continue},
                _=>unreachable!()
            };
            v.push(tag);
            v.extend(n.to_le_bytes());
            if let Argument::Text(s)=a {v.extend(s.as_bytes())}
        }
    }
    fn sample(r:&Refusal,w:&[u8]){
        let mut a=Vec::new();
        args(r,&mut a);
        let status=match check_wire(w,r){Ok(())=>0,Err(s) if s.contains("missing")=>1,Err(_)=>2};
        let lit=|v:&[u8]|v.iter().map(|x|format!("\\x{x:02x}")).collect::<String>();
        println!("st_wire_case(args: b\"{}\",wire: b\"{}\",expected: {status})",lit(&a),lit(w));
    }
    pub fn cases(){
        let all=fixture();
        let expected=all.iter().find(|r|r.code=="E0340").unwrap();
        let want=encode(expected);
        let lit=|v:&[u8]|v.iter().map(|x|format!("\\x{x:02x}")).collect::<String>();
        let old=std::panic::take_hook();
        std::panic::set_hook(Box::new(|_|{}));
        for payload in [Ok(()),std::panic::catch_unwind(||std::panic::panic_any(encode(expected))),
                        Err(Box::new(expected.clone())),Err(Box::new(all.iter().find(|r|*r!=expected).unwrap().clone()))] {
            let (kind,got)=match &payload {
                Ok(())=>(0,Vec::new()),
                Err(e)=>match e.downcast_ref::<Refusal>() {
                    Some(r)=>(1,encode(r)),None=>(2,e.downcast_ref::<Vec<u8>>().unwrap().clone())
                }
            };
            let status=match check_receipt(payload,expected) {
                Ok(())=>0,Err(e) if e.contains("missing")=>1,Err(e) if e.contains("not shared")=>2,Err(_)=>3
            };
            println!("st_payload(kind: {kind},got: b\"{}\",want: b\"{}\")=={status}",lit(&got),lit(&want));
        }
        std::panic::set_hook(old);
        for r in &all{sample(r,&encode(r))}
        let r=all.iter().find(|r|r.code=="E0344").unwrap();
        sample(r,&zero_argument_bytes(&encode(r)));
        sample(all.iter().find(|r|r.code=="E0340").unwrap(),&[]);
        if let Some(r)=all.iter().find(|r|r.code=="E0353"){sample(r,&encode(all.last().unwrap()))}
    }
}

fn tick_cases(){
    use exact_game_core::data::Hasher;
    let row=[1u32,0x80000000,3,0x7fa00001,0x3f800000,0,9];
    for prev in [0u64,u64::MAX,42] {
        let mut h=Hasher::new();
        h.raw(&prev.to_le_bytes());
        let bytes:Vec<_>=row.into_iter().flat_map(u32::to_le_bytes).collect();
        h.raw(&bytes);
        let lit=bytes.iter().map(|x|format!("\\x{x:02x}")).collect::<String>();
        println!("st_tick_case(prev: {prev},bytes: b\"{lit}\",want: {})",h.finish());
    }
}

fn format_vectors(){
    fn emit(code:u32,n:u32,msg:String){
        let bytes=msg.bytes().map(|x|format!("\\x{x:02x}")).collect::<String>();
        println!("st_format_case(code: {code},n: {n},msg: b\"{bytes}\")");
    }
    include!(concat!(env!("S"),"/formats.rs"));
}
