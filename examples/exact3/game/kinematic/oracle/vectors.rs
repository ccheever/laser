use exact_game_core::Entity;
use exact_game_physics_kinematic::Pair;
fn entity(x:u64)->Entity {Entity{index:(x>>32) as u32,generation:x as u32}}
fn low(a:u64,b:u64)->u64 {
    let e=Pair::of(entity(a),entity(b)).low;
    (e.index as u64)<<32|e.generation as u64
}
fn main(){
    fixtures::run();script_digest();placement();bench();raw_args();capability();platforms::inspect();
    let mut seed=17u64;
    for (a,b) in [(0,1<<32),(2<<32,0),(1,0),(7,7),(u64::MAX,1<<32)]
        .into_iter().chain((0..16).map(|_|{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed,seed.rotate_left(43))})) {
        println!("kin_pair_of(a: {a}, b: {b})=={}",low(a,b));
    }
}
mod fixtures {
    use exact_game_core::*;
    use exact_game_core::math::{self,Pose,Vec3,Quat};
    use exact_game_collide::{self as collide,Collider,Shape,Contact,Phase};
    use exact_game_physics_kinematic::{self as kinematic,Character,Limits,touching,walk};
    use exact_game_spatial::Grid;
    pub(super) fn registration<L:Limits>()->Registration{kinematic::register::<L>(collide::register::<Two>(Registration::new()))}
    include!(concat!(env!("S"),"/fixture.rs"));
    fn refusals() {
        use std::panic::{catch_unwind,AssertUnwindSafe};
        for case in 0..19 {
            let mut c=Character::new(0.5,2.0);
            let mut motion=Vec3::ZERO;
            match case {
                0=>c.radius=0.0, 1=>c.height=0.99, 2=>c.slope=std::f32::consts::FRAC_PI_2,
                3=>c.step=-1.0, 4=>c.snap=-1.0, 5=>c.skin=0.0, 6=>c.skin=c.radius,
                7=>c=c.in_plane(Vec3::ZERO), 8=>c=c.in_plane(Vec3::new(f32::INFINITY,0.0,0.0)),
                9=>motion.x=f32::NAN, 10=>c.radius=f32::INFINITY, 11=>c.height=1.0,
                15=>c.skin=f32::NAN,
                16=>{c.height=1.0f32.next_down();c=c.in_plane(Vec3::new(0.,0.6,0.8));},
                17=>c=c.in_plane(Vec3::new(0.,0.6,0.8)),
                18=>c.skin=c.radius.next_down(),
                _=>{}
            }
            let mut sim=Sim::new::<Walk>(Course::Flat,1,Identity::default()).unwrap();
            let mut who=(0,0);
            let mut message=String::new();
            let code=catch_unwind(AssertUnwindSafe(||sim.edit(|w|{
                let t=Transform(Pose::IDENTITY);
                let e=match case {
                    12=>w.spawn((t,)), 13=>w.spawn((c,)),
                    _=>w.spawn((t,c))
                };
                who=(e.index,e.generation);
                if case==14 {
                    let parent=w.spawn((Transform(Pose::IDENTITY),));
                    w.set_parent(e,Some(parent)).unwrap();
                }
                walk(w,e,motion);
            }))).err().map_or(0,|err|{
                let msg=err.downcast_ref::<String>().map(String::as_str)
                    .or_else(||err.downcast_ref::<&str>().copied()).unwrap();
                message=msg.into();
                if msg.contains("give it a radius"){320}
                else if msg.contains("has no Character"){321}
                else if msg.contains("give it finite coordinates"){322}
                else if msg.contains("has a parent"){323}
                else if msg.contains("has no Transform"){324}
                else {panic!("{msg}")}
            });
            if case==15 || case==16 {assert_eq!(code,320,"{message}");}
            if case==17 || case==18 {assert_eq!(code,0,"{message}");}
            let (nx,ny,nz)=c.plane.map_or((0.,0.,0.),|v|(v.x,v.y,v.z));
            let bits=[c.radius,c.height,c.slope,c.step,c.snap,c.skin,nx,ny,nz,motion.x]
                .into_iter().flat_map(f32::to_le_bytes).map(|n|format!("\\x{n:02x}")).collect::<String>();
            if code!=0 {
                let raw=message.bytes().map(|b|format!("\\x{b:02x}")).collect::<String>();
                println!("kin_message(data: b\"{bits}\", planar: {}, touches: {}, code: {code}, a: {}, b: {}, expected: b\"{raw}\")",c.plane.is_some(),c.touches,who.0,who.1);
            }
            println!("kin_check_case(data: b\"{bits}\", planar: {}, present: {}, parent: {}, transform: {})=={code}",
                c.plane.is_some(),case!=12,case==14,case!=13);
        }
    }
    pub fn run(){
        refusals();
        for i in [0,24,25,49,50,99] {
            let m=bench_motion(i);
            println!("kin_bench_case(i: {i}, x: {}, y: {}, z: {})",m.x.to_bits(),m.y.to_bits(),m.z.to_bits());
        }
        for &(r,h) in CASES {
            let c=Character::new(r,h);
            println!("kin_defaults(radius: {}, height: {}, slope: {}, step: {}, snap: {}, skin: {})",
                r.to_bits(),h.to_bits(),c.slope.to_bits(),c.step.to_bits(),c.snap.to_bits(),c.skin.to_bits());
        }
        let mut sim=Sim::new::<Walk>(Course::Flat,1,Identity::default()).unwrap();
        for i in 1..=50 {
            let v=sim.edit(|w|{let e=character(w);walk(w,e,Vec3::new(0.1,-0.1,0.0));w.require::<Transform>(e).0.translation});
            if [1,2,10,20,50].contains(&i) {
                println!("kin_flat_course(n: {i}, x: {}, y: {})",v.x.to_bits(),v.y.to_bits());
            }
        }
        for scenario in [0,1] {
            let mut w=Sim::new::<Scenes>(scenario,1,Identity::default()).unwrap();
            w.edit(|w|{
                let empty=w.resource::<kinematic::Touching>().clone();
                let first=heard(w)[0];
                let label=w.resource::<kinematic::Touching>().paged_difference(&empty).unwrap().a;
                let pair=kinematic::Pair::of(first.low,first.high);
                let raw=data::encode(&pair).iter().map(|b|format!("\\x{b:02x}")).collect::<String>();
                w.despawn(first.low);
                w.despawn(first.high);
                let last=heard(w)[0];
                let key=|e:Entity|((e.index as u64)<<32)|e.generation as u64;
                let phase=|p:Phase|if p==Phase::Began {2}else{3};
                println!("kin_transition(low: {}, high: {}, begin: {}, end: {}, encoded: b\"{raw}\", label: b\"{label}\")",
                    key(first.low),key(first.high),phase(first.phase),phase(last.phase));
            });
        }
        let mut scene=Sim::new::<Scenes>(2,1,Identity::default()).unwrap();
        let a=scene.edit(heard);
        let b=scene.edit(heard);
        let mut data=String::new();
        for c in a {data.push_str(&format!("\\x{:02x}\\x{:02x}",c.low.index,c.high.index));}
        println!("kin_sensors(expected: b\"{data}\", again: {})",b.len());
    }
}
#[path="SCRIPT_PATH"]
mod script;
fn script_digest(){
    use exact_game_core::{Sim,Identity};
    let mut sim=Sim::new::<script::Crowd>((),7,Identity::default()).unwrap();
    sim.step(script::TICKS);
    let value=script::digest();
    let raw=format!("{value:#018x}\n").bytes().map(|b|format!("\\x{b:02x}")).collect::<String>();
    println!("kin_print_vector(script: {}, world: {}, expected: b\"{raw}\")",sim.world().resource::<script::Digest>().0,sim.hash());
    println!("kinematic_digest(script: {}, world: {})=={value}",sim.world().resource::<script::Digest>().0,sim.hash());
    println!("kin_digest(script: {}, world: {})=={}",sim.world().resource::<script::Digest>().0,sim.hash(),script::digest());
}

fn placement(){
    use exact_game_core::math::{Pose,Vec3,Quat};
    let blocker=Pose{translation:Vec3::new(2.0,-0.0,0.0),rotation:Quat{w:2.0,..Quat::IDENTITY},..Pose::IDENTITY};
    let p=Pose{translation:blocker.admitted().translation,..Pose::IDENTITY};
    let (t,q,s)=(p.translation,p.rotation,p.scale);
    let bits=[t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z];
    let raw:String=bits.into_iter().flat_map(f32::to_le_bytes).map(|b|format!("\\x{b:02x}")).collect();
    println!("kin_placement_vector(b\"{raw}\")");
}

fn bench(){
    let mut samples:Vec<_>=(1..=30).rev().map(|n|f64::from(n)*1e6/100.0).collect();
    samples.sort_by(f64::total_cmp);
    for i in [0u32,6,7,252,253,63999] {
        let (x,y,z)=((i%253) as f32-126.5,0.5+(i%7) as f32*0.02,(i/253) as f32-126.5);
        println!("kin_bench_vector(i: {i}, x: {}, y: {}, z: {}, median: {})",x.to_bits(),y.to_bits(),z.to_bits(),samples[15].to_bits());
    }
}

fn raw_args(){
    use exact_game_core::data::refusal::Argument;
    for bits in [0x7f800001,0xffc34567,0x80000000,0x7fc00000] {
        let Argument::Float(stored)=Argument::from(f32::from_bits(bits)) else{unreachable!()};
        println!("kin_raw_case(bits: {bits}, stored: {stored})");
    }
}

fn capability(){
    use exact_game_core::*;
    use exact_game_physics_kinematic::Kinematic;
    let mut sim=Sim::new::<script::Crowd>((),7,Identity::default()).unwrap();
    let name=sim.edit(|w|w.capability::<Kinematic>().name());
    let raw=name.as_bytes().iter().map(|b|format!("\\x{b:02x}")).collect::<String>();
    println!("kin_name_case(b\"{raw}\")");
    for (on,ground) in [(0,0u32),(7,32),(u32::MAX,99)] {
        use exact_game_physics_kinematic::{Body,Riding};
        let key=entity((u64::from(ground)<<32)|5);
        let mut tape=data::encode(&Body{on});
        tape.extend(data::encode(&Riding{ground:key,local:math::Vec3::new(-0.0,0.25,12.0)}));
        let bytes=tape.iter().map(|b|format!("\\x{b:02x}")).collect::<String>();
        println!("kin_component_case(on: {on}, ground: {ground}, expected: b\"{bytes}\")");
    }
}

mod platforms {
    use super::fixtures::registration;
    use exact_game_core::{*,math::{Pose,Vec3}};
    use exact_game_collide::{Collider,Shape};
    use exact_game_physics_kinematic::{walk,Character,Limits,Riding,touching};
    include!(concat!(env!("S"),"/riding.rs"));
    pub fn inspect(){
        for tiny in [false,true]{
            let mut sim=Sim::new::<Platform>(tiny,1,Identity::default()).unwrap();
            sim.edit(|w|{
                ride(w,Vec3::ZERO);
                let point=x(w,ON);
                let local=w.require::<Riding>(ON).local;
                let at=w.require::<Transform>(PLATFORM).0;
                let by=Vec3::new(1.0,0.5,0.0);
                let moved=ride(w,by).0;
                let raw=[point.y,at.translation.y,at.scale.x,local.y,moved.x,moved.y]
                    .into_iter().flat_map(f32::to_le_bytes).map(|b|format!("\\x{b:02x}")).collect::<String>();
                println!("kin_ride_vector(b\"{raw}\")");
            });
        }
    }
}
