use super::*;
use std::fmt::Write;
fn current(sim:&Sim)->Rover{
    *sim.world().query::<&Rover>().iter().next().unwrap().1
}
#[test]
fn vectors(){
    let mut v=String::new();
    let mut seed=34u32;
    for (i,stride) in [Args::default().stride,48,0,1,7,9,24,128,255].into_iter().enumerate(){
        let mut sim=Sim::new::<TheGame>(Args{paused:false,stride},SEED,IDENTITY).unwrap();
        let initial=current(&sim);
        writeln!(v,"pub fn test_run_{i}() -> bool:\n\tvar r:FixedArray[i32,4]=fixed_new()\n\tif not ct_setup(edit rover:r.as_mut_slice()): return false").unwrap();
        check(&mut v,initial);
        for at in 0..28 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mask=match at{0=>1,1..=8=>0,9..=12=>8,13=>4,14=>2,15=>15,_=>seed>>28};
            let before=current(&sim);
            for (bit,key) in ["right","left","back","forward"].iter().enumerate(){
                if mask&(1<<bit)!=0{
                    for kind in [InputKind::Pressed(key.to_string()),InputKind::Released(key.to_string())]{
                        sim.input(InputEvent{at:sim.tick(),player:Player(0),kind}).unwrap();
                    }
                }
            }
            sim.step(1);
            let r=current(&sim);
            let tag=if before==r {0}else if (before.x,before.z)==(r.x,r.z){1}else if (r.x,r.z)==(r.target_x,r.target_z){3}else{2};
            writeln!(v,"\tif ct_tick(edit rover:r.as_mut_slice(),keys:{mask},stride:{stride})!={tag}: return false").unwrap();
            check(&mut v,r);
        }
        writeln!(v,"\treturn true").unwrap();
    }
    writeln!(v,"pub fn test_moods() -> bool:").unwrap();
    for mood in [Mood::GoldenHour,Mood::Day,Mood::Twilight,Mood::Night]{
        writeln!(v,"\tif ct_next({})!={}: return false",mood as u32,mood.next() as u32).unwrap();
    }
    writeln!(v,"\treturn ct_default()=={}",Args::default().stride).unwrap();
    scene(&mut v);
    trace(&mut v);
    catalog(&mut v);
    std::fs::write(env!("VECTORS"),v).unwrap();
}
fn check(v:&mut String,r:Rover){
    writeln!(v,"\tif r[0]!={} or r[1]!={} or r[2]!={} or r[3]!={}: return false",r.x,r.z,r.target_x,r.target_z).unwrap();
}
fn scene(v:&mut String){
    let sim=Sim::new::<TheGame>(Args::default(),SEED,IDENTITY).unwrap();
    let c=courtyard_camera(&sim.world()).pose;
    let t=c.translation;
    let q=c.rotation;
    writeln!(v,"pub fn test_camera() -> bool:\n\tvar a:FixedArray[f32,7]=fixed_new()\n\tif not ct_camera(x:-24,z:72,edit pose:a.as_mut_slice()): return false").unwrap();
    for (i,x) in [t.x,t.y,t.z,q.x,q.y,q.z,q.w].into_iter().enumerate(){
        writeln!(v,"\tif f32_to_bits(a[{i}])!={}: return false",x.to_bits()).unwrap();
    }
    writeln!(v,"\treturn true").unwrap();
    for mood in [Mood::GoldenHour,Mood::Day,Mood::Twilight,Mood::Night]{
        let e=mood.lighting().exposure;
        let g=powf(2.,-e);
        let tag=mood as u32;
        let gain=[10.,6.,22.,28.][tag as usize];
        writeln!(v,"pub fn test_lamp_{tag}() -> bool:\n\tvar b:FixedArray[f32,6]=fixed_new()\n\tif not ct_glow(mood:{tag},exposure:f32_from_bits({}),edit values:b.as_mut_slice()): return false",e.to_bits()).unwrap();
        for (i,x) in [g*2.2,g*1.15,g*0.34,g*1.85,g*gain,g].into_iter().enumerate(){
            writeln!(v,"\tif f32_to_bits(b[{i}])!={}: return false",x.to_bits()).unwrap();
        }
        writeln!(v,"\treturn true").unwrap();
    }
    writeln!(v,"pub fn test_height() -> bool:").unwrap();
    for (x,z) in [(0.0,0.0),(11.0,3.0),(21.0,-7.0),(-60.0,60.0)]{
        let y=height(x,z);
        writeln!(v,"\tif f32_to_bits(ct_height(x:{x:?},z:{z:?}))!={}: return false",y.to_bits()).unwrap();
    }
    writeln!(v,"\treturn true").unwrap();
}
include!("height.rs");
include!("trace.rs");
include!("catalog.rs");
