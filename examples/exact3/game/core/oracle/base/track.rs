use exact_game_core::{Curve, Phase, Tick, Track, TrackValue};
use exact_game_core::math::{Pose, Quat, Vec2, Vec3};

fn v(v: Vec3) -> [u32;3] { [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()] }
fn q(q: Quat) -> [u32;4] { [q.x.to_bits(), q.y.to_bits(), q.z.to_bits(), q.w.to_bits()] }
fn pose(p: Pose) -> Vec<u32> {
    v(p.translation).into_iter().chain(q(p.rotation)).chain(v(p.scale)).collect()
}

fn run<T: TrackValue>(kind: u32, curve: Curve, values: [T;3], words: impl Fn(T)->Vec<u32>,
                       when: (u64, u16), ticks: u32) {
    let [a,b,c] = values;
    let old = Track { value: a, target: b, start: Tick(0xffff_ffff), phase: Phase::from_bits(16384),
                      ticks: 4, curve };
    let (now, phase) = (Tick(when.0), Phase::from_bits(when.1));
    for field in [u64::from(kind), words(a).len() as u64, old.start.0, u64::from(old.phase.bits()),
                  u64::from(old.ticks), curve as u64, now.0, u64::from(phase.bits()), u64::from(ticks)] {
        eprintln!("{field}");
    }
    for x in values { for n in words(x) { eprintln!("{n}"); } }
    println!("{}", u32::from(c.is_finite()));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| old.retarget(now,phase,c,ticks)));
    match result {
        Err(err) => {
            let msg = err.downcast_ref::<String>().map(String::as_str)
                .or_else(|| err.downcast_ref::<&str>().copied()).unwrap();
            if msg.contains("positive duration") { println!("1"); }
            else { assert!(msg.contains("finite target")); println!("2"); }
        }
        Ok(t) => {
            println!("0");
            for n in [t.start.0,u64::from(t.phase.bits()),u64::from(t.ticks),t.curve as u64] { println!("{n}"); }
            for x in [t.value,t.target,t.at_fraction(Tick(now.0+1),f32::from_bits(0x3e800101))] {
                for n in words(x) { println!("{n}"); }
            }
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a = Pose::IDENTITY;
    let b = Pose { translation: Vec3::new(1.0, 3.25, -5.0),
                   rotation: Quat { x: 0.6, y: 0.0, z: 0.0, w: -0.8 },
                   scale: Vec3::new(1.5, 0.5, 2.0) };
    let c = Pose { translation: Vec3::new(-8.0, 0.0, 0.25),
                   rotation: Quat { x: 0.0, y: 1.0, z: 0.0, w: 0.0 }, ..a };
    let mid = (0x1_0000_0001, 32767);
    for curve in include!("track_def.rs") {
        for when in [(0xffff_fffe,65535),(0xffff_ffff,16384),mid,(0x1_0000_0003,16384)] {
            run(0,curve,[-0.0f32, 2.25, -0.5], |x| vec![x.to_bits()], when, 3);
            run(1,curve,[[[0u8,3],[255,17]],[[255,4],[12,64]],[[42,5],[0,255]]],
                |x| x.into_iter().flatten().map(u32::from).collect(), when, 3);
            run(2,curve,[a.rotation,b.rotation,c.rotation], |x| q(x).to_vec(), when, 3);
            run(3,curve,[[a,b],[b,c],[c,a]],|x| x.into_iter().flat_map(pose).collect(), when, 3);
        }
        run(4,curve,[Vec2::ZERO,Vec2::new(1.5,-4.0),Vec2::new(-1.0,3.0)],|x|vec![x.x.to_bits(),x.y.to_bits()],mid,5);
        run(5,curve,[a.translation,b.translation,c.translation], |x| v(x).to_vec(),mid,5);
        run(1,curve,[[0u8;0];3],|_| vec![],mid,1);
    }
    for i in 0..10 {
        let mut p = a;
        let parts = [&mut p.translation.x,&mut p.translation.y,&mut p.translation.z,
                         &mut p.rotation.x,&mut p.rotation.y,&mut p.rotation.z,&mut p.rotation.w,
                         &mut p.scale.x,&mut p.scale.y,&mut p.scale.z];
        *parts[i] = [f32::NAN,f32::INFINITY,f32::NEG_INFINITY][i%3];
        run(3,Curve::Linear,[[a,b],[b,c],[a,p]],|x|x.into_iter().flat_map(pose).collect(),mid,1);
    }
    for target in [f32::NAN,0.0] {
        run(0,Curve::EaseIn,[0.0,1.0,target],|x|vec![x.to_bits()],mid,0);
    }
}
