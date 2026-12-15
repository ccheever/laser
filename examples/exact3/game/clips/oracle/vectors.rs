use exact_game_clips::*;
fn main() {
    let mut bytes = Vec::new();
    let mut n = 0;
    let mut x = 0xbad5eed_u32;
    for name in ["", "walk", "run", "gait", "clip-be7b4a22a7740d14", "clip-a530dd7e19b682cf",
                 "field", "moth", "wall.west", "west/light", "a/b.2", "é", "雪", "a\0b"]
        .into_iter().map(str::to_string).chain((0..64).map(|_|{
            x=x.wrapping_mul(1664525).wrapping_add(1013904223); format!("k{x}")
        })) {
        let id=ClipId::of(&name).0;
        assert_eq!(id,SpaceId::of(&name).0);
        bytes.extend(id.to_le_bytes());
        bytes.extend((name.len() as u32).to_le_bytes());
        bytes.extend(name.as_bytes());
        n+=1;
    }
    emit("names", &bytes, n);
    clocks();
    springs();
}
fn emit(tag:&str, bytes:&[u8], n:usize) {
    print!("{tag} {n} ");
    for b in bytes {print!("{b:02x}");}
    println!();
}
use exact_game_core::{Tick,Curve};
fn clocks(){
    let mut cursors=vec![];
    let mut samples=vec![];
    for length in [1,3,5,10,65535] {
        let clip=Clip::build("a",length).finish().unwrap();
        for mode in [Mode::Loop,Mode::Once,Mode::PingPong] {
            for rate in [ONE,-ONE,ONE*2,i32::MIN,i32::MAX,0] {
                for (start,now,phase) in [(10,9,0.5),(10,10,0.5),(0,0,0.0),(0,4,0.25),
                    (0,(1<<47)-1,0.125),(0,1<<47,0.0),(0,(1<<47)+1,0.5),
                    (0,(1<<48)-1,0.25),(0,1<<48,0.0),(0,(1<<48)+1,0.5),(0,u64::MAX,0.5)]{
                    let cursor=Cursor{start:Tick(start),rate,mode};
                    let pos=cursor.sample(&clip,Tick(now),phase).entries_fixed().next().unwrap().1;
                    for x in [length,rate as u32,mode as u32,phase.to_bits()] {cursors.extend(x.to_le_bytes());}
                    for x in [start,now,pos] {cursors.extend(x.to_le_bytes());}
                }
            }
        }
        for tick in [0,1,5,65535,u32::MAX]{
            for phase in [-1.,0.,0.1,0.99998474,1.,2.,f32::NAN] {
                let pos=sample(&clip,tick,phase).entries_fixed().next().unwrap().1;
                for x in [length,tick,phase.to_bits()]{samples.extend(x.to_le_bytes());}
                samples.extend(pos.to_le_bytes());
            }
        }
    }
    emit("cursor",&cursors,cursors.len()/40);
    emit("sample",&samples,samples.len()/20);
    let mut frames=vec![];
    let mut markers=vec![];
    let mut steps=0;
    let clip=Clip::build("a",3).marker(0,"begin").marker(1,"a").marker(1,"b").marker(3,"end").finish().unwrap();
    let library=Library::new(vec![clip],vec![]).unwrap();
    let id=ClipId::of("a");
    for mode in [Mode::Once, Mode::Loop, Mode::PingPong] {
        for rate in [-262145,-65536,0,32769,65536,524288] {
            let mut p=Playing::new(id,mode);
            p.set_rate(rate);
            p.seek(32768);
            for _ in 0..8{
                let captured=FrameClips::read(&library,Playback::Playing(&p));
                let state=[mode as u32,rate as u32,p.phase(),p.back() as u32,p.done() as u32];
                for phase in [0.0_f32,0.125,0.5,0.99998474,1.0]{
                    let v=captured.at(phase).next().unwrap();
                    for x in state.into_iter().chain([phase.to_bits(),v.position as u32,captured.moving() as u32]){
                        frames.extend(x.to_le_bytes());
                    }
                }
                let mut events=vec![];
                p.step(&library,&mut events);
                for x in state.into_iter().chain([p.phase(),p.back() as u32,p.done() as u32,events.len() as u32]).chain(events){
                    markers.extend(x.to_le_bytes());
                }
                steps+=1;
            }
        }
    }
    emit("frames",&frames,frames.len()/32);
    emit("markers",&markers,steps);
    let mut fades=vec![];
    let p=Playing::new(id,Mode::Loop);
    for ease in [Curve::Linear,Curve::EaseIn,Curve::EaseOut,Curve::EaseInOut,Curve::Step]{
        for (elapsed,ticks) in [(0,4),(1,4),(3,4),(4,4),(0,0),(u32::MAX-1,u32::MAX)]{
            for phase in [0.0,0.25,0.5,1.0]{
                let f=Fading{from:p,elapsed,ticks,ease};
                let weight=f.sample(&library,&p,phase).entries_fixed().last().unwrap().2;
                for v in [elapsed,ticks,ease as u32,phase.to_bits(),weight.to_bits()] {fades.extend(v.to_le_bytes());}
            }
        }
    }
    emit("fades",&fades,fades.len()/20);
}

fn springs(){
    use exact_game_core::data::refusal::Argument;
    let mut rows=vec![];
    let mut record=|s:Spring,now:u64,phase:f32,hz:u32|{
        let (status,x,v)=match s.check(hz){
            Ok(())=>{
                let (x,v)=s.at(Tick(now),phase,hz);
                (0,x,v)
            }
            Err(e)=>{
                let Argument::Nested(why)=e.0.data.arguments.last().unwrap() else {panic!()};
                (why.code[1..].parse::<u32>().unwrap(),s.value,s.velocity)
            }
        };
        for f in [s.value,s.velocity,s.target,s.phase,s.stiffness,s.damping,s.mass,phase] {rows.extend(f.to_le_bytes());}
        rows.extend(s.start.0.to_le_bytes());
        rows.extend(now.to_le_bytes());
        for b in [hz,status,x.to_bits(),v.to_bits()]{rows.extend(b.to_le_bytes());}
    };
    for (k,c) in [(170.,10.),(100.,20.),(100.,50.)]{
        let s=Spring{velocity:3.,target:1.,..Spring::new(2.,k,c,1.)};
        for n in [0,1,7,30,61,240,600]{record(s,n,0.,60);}
        record(s,30,0.25,60);
        let mut moved=s;
        moved.retarget(Tick(30),0.25,-4.,60);
        for phase in [0.,0.25,0.75]{record(moved,30,phase,60);}
    }
    for turns in [0.1,3.0e-5,134217728.,268435456.*0.999,268435456.*1.001]{
        let w=turns*std::f64::consts::TAU*60.;
        let s=Spring{value:1.,..Spring::new(0.,(w*w) as f32,0.,1.)};
        for k in (2..=62).step_by(4) {
            record(s,1u64<<k,0.,60);
            record(s,(1u64<<k)-1,0.,60);
        }
    }
    let s=Spring{value:1.,start:Tick(10),..Spring::new(0.,1.,0.,1.)};
    for target in [1e20,-3e30,0.,7.5] {
        for phase in [0.,0.5] {record(Spring{target,phase,..s},10,phase,1);}
    }
    for (n,phase) in [(0,0.99),(9,0.5),(10,0.5),(11,5.),(u64::MAX,0.75)] {record(s,n,phase,1);}
    record(s,0,0.,0);
    for bad in [Spring{mass:0.,..s},Spring{damping:-1.,..s},Spring{stiffness:0.,..s},Spring{phase:f32::INFINITY,..s},
        Spring{value:f32::MAX,target:-f32::MAX,..s},Spring{value:f32::MAX,stiffness:4.,..s}]{
        record(bad,10,0.,1);
    }
    emit("spring",&rows,rows.len()/64);
}
