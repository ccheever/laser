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
    std::fs::write(env!("VECTORS"),v).unwrap();
}
fn check(v:&mut String,r:Rover){
    writeln!(v,"\tif r[0]!={} or r[1]!={} or r[2]!={} or r[3]!={}: return false",r.x,r.z,r.target_x,r.target_z).unwrap();
}
