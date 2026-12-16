mod rotations;
mod packed;
mod motion_edges;
include!("receipts.rs");
use exact_game_core::math as exact_game_math;
use exact_game_clips::*;
fn main() {
    rotations::record(); packed::record(); motion_edges::record(); receipts(); mixed_clocks(); examples(); segments::record(); requests(); anchors(); spring_limits();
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
        bytes.extend((u32::try_from(name.len()).expect("length exceeds the target format")).to_le_bytes());
        bytes.extend(name.as_bytes());
        n+=1;
    }
    emit("names", &bytes, n);
    clocks();
    springs();
    key_forms(); invalid_curves(); space_cases(); validation();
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
                    for x in state.into_iter().chain([phase.to_bits(),u32::try_from(v.position).expect("value exceeds the target format"),captured.moving() as u32]){
                        frames.extend(x.to_le_bytes());
                    }
                }
                let mut events=vec![];
                p.step(&library,&mut events);
                for x in state.into_iter().chain([p.phase(),p.back() as u32,p.done() as u32,u32::try_from(events.len()).expect("length exceeds the target format")]).chain(events){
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
    // A phase of one must not be folded into a large, rounded tick count.
    for bits in [0x3f7fffff,0x3f800000,0x3f800001] {
        for phase in [f32::from_bits(bits),-f32::from_bits(bits)] {
            record(s,(1u64<<54)+10,phase,1);
        }
    }
    emit("spring",&rows,rows.len()/64);
}
use exact_game_core::math::Quat;
include!(env!("KEY_FORMS"));
fn record_curves(data:&mut Vec<u8>,kind:Kind,channels:&[Channel]){
    data.push(kind as u8);
    for c in channels{
        for k in &c.keys{
            let (tag,out,into)=match k.interp{
                Interp::Step=>(0u32,[0.;4],[0.;4]),
                Interp::Linear=>(1,[0.;4],[0.;4]),
                Interp::Cubic{out,into}=>(2,out,into)
            };
            data.extend(k.tick.to_le_bytes());
            data.extend(tag.to_le_bytes());
            for f in k.value.into_iter().chain(out).chain(into){data.extend(f.to_le_bytes());}
        }
    }
    for pos in [0,1,32768,65536,131072,393216,589824,786432]{
        let mut values=vec![];
        data.extend(u64::to_le_bytes(pos));
        for (i,c) in channels.iter().enumerate(){
            let (v,step)=curves::sample(kind,c.keys.len(),|index|c.keys[index],pos).unwrap();
            values.push((v,(i+1) as f32,step));
            data.push(step as u8);
            let result=curves::blend(kind,&values).unwrap();
            for f in v.into_iter().chain(result) {data.extend(f.to_le_bytes());}
        }
    }
}
fn invalid_curves(){
    let mut d=vec![];
    d.push(curves::sample(Kind::Number,0,|_|panic!(),0).is_some() as u8);
    for kind in [Kind::Number,Kind::Rotation]{
        for (weight,count) in [(1.,0),(0.,1),(-1.,1),(f32::NAN,1),(f32::INFINITY,1),(1.,1),(1.,3),(1.,4)]{
            let value=if kind==Kind::Number && count==1 {[1.;4]}else{[0.,0.,0.,1.]};
            let v=vec![(value,weight,false);count];
            let available=curves::blend(kind,&v).is_some();
            d.extend([kind as u8,u8::try_from(count).expect("value exceeds the target format"),u8::try_from(available).expect("value exceeds the target format")]);d.extend(weight.to_le_bytes());
        }
    }
    emit("invalid",&d,17);
}

fn reason(e: ClipError)->u32 {
    use exact_game_core::data::refusal::Argument;
    let mut r=&e.0.data;
    while let Some(Argument::Nested(child))=r.arguments.last(){ r=child; }
    r.code[1..].parse().unwrap()
}

fn space_cases(){
    let ids=["idle","walk","run","long"].map(ClipId::of);
    let clips=["idle","walk","run","long"].map(|n|Clip::build(n,1).finish().unwrap());
    let spaces=[
        Space::line("still",&[(0.,ids[0])]),
        Space::line("gait",&[(0.,ids[0]),(1.,ids[1]),(2.,ids[2])]),
        Space::plane("plane",&[([0.,0.],ids[0]),([1.,0.],ids[1]),([0.,1.],ids[2]),([1.,1.],ids[3])],&[[0,1,2],[1,3,2]])
    ];
    let lib=Library::new(clips.to_vec(),spaces.to_vec()).unwrap();
    let mut data=vec![];
    for (tag,space) in spaces.iter().enumerate(){
        let id=lib.space_id(space.name()).unwrap();
        for x in [-f32::MAX,-1.,-0.,0.,0.25,0.5,0.75,1.,1.5,2.,3.,f32::MAX,f32::NAN]{
            for y in [-1.,0.,0.25,0.5,1.,2.,f32::INFINITY]{
                let mut row=[0u32;10];
                row[..3].copy_from_slice(&[tag as u32,x.to_bits(),y.to_bits()]);
                match lib.weights(id,[x,y]){
                    Ok(w)=>for i in 0..3{
                        row[4+i]=u32::try_from(ids.iter().position(|&v|v==w.clips[i]).unwrap()).expect("value exceeds the target format");
                        row[7+i]=w.weights[i].to_bits();
                    },
                    Err(e)=>row[3]=reason(e)
                }
                for v in row {data.extend(v.to_le_bytes());}
            }
        }
    }
    emit("spaces",&data,data.len()/40);
}

fn validation(){
    let mut frames=vec![];
    for value in [i32::MIN,-16777217,-16777216,-123,-1,0,1,16777216,16777217,i32::MAX]{
        frames.extend(value.to_le_bytes());
        frames.extend(Key::step(0,value).value[0].to_le_bytes());
    }
    emit("packed",&frames,frames.len()/8);
    let mut flip=vec![];
    for n in [0usize,1,2,3,16]{
        for ticks in [0,1,4096,65535,65536,u32::MAX]{
            let status=Clip::flipbook("walk",&vec![0;n],ticks).err().map_or(0,reason);
            for x in [u32::try_from(n).expect("value exceeds the target format"),ticks,status]{flip.extend(x.to_le_bytes());}
        }
    }
    emit("flip",&flip,flip.len()/12);
    let mut keys=vec![];
    for kind in [Kind::Number,Kind::Vec2,Kind::Vec3,Kind::Colour,Kind::Rotation,Kind::Frame]{
        for v in [[0.;4],[1.,0.,0.,0.],[0.5,0.,0.,0.],[1.,-0.,0.,0.],[1.,2.,3.,4.],[f32::INFINITY,0.,0.,0.],[16777218.,0.,0.,0.]]{
            for (tick,tag) in [(1,0),(3,0),(2,1),(0,2),(1,3)]{
                let mut out=[0.;4]; if tag==3{out[3]=f32::INFINITY;}
                let interp=match tag{0=>Interp::Step,1=>Interp::Linear,_=>Interp::Cubic{out,into:[0.;4]}};
                let key=Key{tick,interp,value:v};
                let err=Clip::build("walk",2).channel("v",kind,vec![key]).finish().err().map_or(0,reason);
                for x in [kind as u32,tick,tag.min(2),err]{keys.extend(x.to_le_bytes());}
                for x in v.into_iter().chain(out).chain([0.;4]){keys.extend(x.to_le_bytes());}
            }
        }
    }
    emit("keys",&keys,keys.len()/64);
    let mut bounds=vec![];
    for kind in [Kind::Number,Kind::Rotation]{
        for ticks in [1,2,16,65535]{
            for slope in [0.,-4.,-3.,1.,8.,f32::MAX]{
                let a=[1.,0.,0.,0.];let out=[slope,0.,0.,0.];let into=[-slope,0.,0.,0.];
                let keys=vec![Key{tick:0,interp:Interp::Cubic{out,into},value:a},Key{tick:ticks,interp:Interp::Step,value:a}];
                let mut details=[0u64;2];
                let err=Clip::build("walk",ticks).channel("v",kind,keys).finish().err().map_or(0,|e|{
                    use exact_game_core::data::refusal::Argument;
                    let mut r=&e.0.data;
                    while let Some(Argument::Nested(child))=r.arguments.last(){r=child;}
                    for (dst,arg) in details.iter_mut().zip(&r.arguments){
                        let Argument::Float64(bits)=arg else {panic!()};
                        *dst=*bits;
                    }
                    reason(e)
                });
                for x in [kind as u32,ticks,err]{bounds.extend(x.to_le_bytes());}
                for x in a.into_iter().chain(a).chain(out).chain(into){bounds.extend(x.to_le_bytes());}
                for bits in details{bounds.extend(bits.to_le_bytes());}
            }
        }
    }
    emit("bounds",&bounds,bounds.len()/92);
}

fn mixed_clocks(){
    let id=SpaceId::of("gait");
    let line=Space::line("gait",&[(0.,ClipId::of("walk")),(1.,ClipId::of("run"))]);
    let mut data=vec![];
    for (x,y) in [(3,11),(65535,65534)]{
        let lib=Library::new(vec![Clip::build("walk",x).finish().unwrap(),Clip::build("run",y).finish().unwrap()],vec![line.clone()]).unwrap();
        for mode in [Mode::Once,Mode::Loop,Mode::PingPong] {
            for (rate,start) in [(ONE,0u64),(-ONE,1<<32),(0,13),(i32::MAX,1<<31),(i32::MIN,91)]{
                let mut b=Blending::new(id,[0.,0.]);
                b.set_rate(rate);b.seek(start);b.set_mode(mode);
                for i in 0..8 {
                    b.param=[ [0.5,0.1234567,0.75,0.375,0.875,0.2,0.9,0.33333334][i],0.];
                    let w=lib.weights(id,b.param).unwrap();
                    let begin=b.fraction();
                    let frame=FrameClips::read(&lib,Playback::Blending(&b));
                    let captured:Vec<_>=frame.at(0.25_f32).map(|e|e.position).collect();
                    b.step(&lib,&mut vec![]);
                    let mut entries=b.sample(&lib,0.).entries_fixed().map(|(_,pos,_)|pos).collect::<Vec<_>>();
                    assert_eq!(entries.len(),2);
                    for v in [u32::try_from(i).expect("value exceeds the target format"),x,y,mode as u32,rate as u32,w.weights[0].to_bits(),w.weights[1].to_bits()]{
                        data.extend(v.to_le_bytes());
                    }
                    for v in [begin,b.fraction(),entries.remove(0),entries.remove(0),captured[0],captured[1]]{data.extend(v.to_le_bytes());}
                }
            }
        }
    }
    emit("mixed",&data,data.len()/76);
}

include!(env!("EXAMPLE_SOURCE"));
fn examples(){
    use exact_game_core::Component;
    let mut components=vec![];
    for id in [Playing::ID,Fading::ID,Blending::ID,Library::ID]{
        components.extend(id.to_le_bytes());
    }
    emit("components",&components,4);
    let words=sampled::stream();
    let full=table::digest();
    let mut file=std::fs::File::create(std::env::var_os("FULL_STREAM").unwrap()).unwrap();
    use std::io::Write;
    file.write_all(&full.to_le_bytes()).unwrap();
    file.write_all(&words).unwrap();
    // Preserve chunks from all parts of the input for Pilot and mutants.
    let mut sample=Vec::new();
    for window in words.chunks(128*1024){sample.extend_from_slice(&window[..16.min(window.len())]);}
    let words=sample;
    let mut hasher=exact_game_core::data::Hasher::new();
    for word in words.chunks_exact(8){hasher.u64(u64::from_le_bytes(word.try_into().unwrap()));}
    let digest=hasher.finish();
    let mut d=digest.to_le_bytes().to_vec();
    d.extend(format!("{digest:#018x}\n").as_bytes());d.extend(&words);
    emit("digest",&d,words.len()/8);
    let mut loops=vec![];
    for (frames,people,blended) in [(0,1,1),(2,0,0),(12,1,1),(3,3,0),(2,4,1)]{
        let mut log=vec![];
        let digest=observed::trace(&mut log,frames,people,blended);
        assert_eq!(digest,run::run(frames,people,blended));
        for v in [frames,people,blended]{loops.extend(v.to_le_bytes());}
        loops.extend(digest.to_le_bytes());loops.extend(log);
    }
    emit("indexed",&loops,5);
    let input=fixture::small_record();
    let mut data=vec![];
    for n in [0,1,31,32,33,63,64,65,100]{
        let start=input.len()-n;
        let mut text=String::new();
        for row in input[start..].chunks(32){
            for b in row {text.push_str(&format!("{b:02x}"));}
            text.push('\n');
        }
        data.extend((u32::try_from(n).expect("value exceeds the target format")).to_le_bytes());
        data.extend((u32::try_from(text.len()).expect("length exceeds the target format")).to_le_bytes());
        data.extend(&input[start..]);data.extend(text.as_bytes());
    }
    emit("hex",&data,9);
}

mod segments;

fn requests(){
    let mut rows=Vec::new();
    let mut cases=0;
    for n in [0usize,1,2,3,5,64,1usize<<32] {
        for step in [false,true] {
            for pos in [0,1,65536,65537,3<<16,9<<16,(u32::MAX as u64)<<16,u64::MAX] {
                let mut log=Vec::new();
                let value=curves::sample(Kind::Number,n,|i|{
                    log.push(i as u64);
                    let tick=u32::try_from(i).expect("value exceeds the target format");
                    Key{tick,value:[tick as f32,1.,2.,3.],interp:if step {Interp::Step} else {Interp::Linear}}
                },pos);
                rows.extend((n as u64).to_le_bytes());
                rows.extend(pos.to_le_bytes());
                rows.extend([step as u8,u8::try_from(log.len()).expect("length exceeds the target format"),value.is_some() as u8,value.is_some_and(|v|v.1) as u8]);
                for f in value.unwrap_or_default().0 {rows.extend(f.to_le_bytes());}
                for i in log {rows.extend(i.to_le_bytes());}
                cases+=1;
            }
        }
    }
    emit("requests",&rows,cases);
}

fn anchors() {
    use exact_game_core::data::{decode,encode};
    let mut rows=Vec::new();
    for (k,c,m) in [(1.,0.,1.),(121.,22.,1.),(200.,50.,2.)] {
        for now in [0,1,19,600,u64::MAX] {
            for phase in [-0.25f32,0.,0.75] {
                let mut s=Spring::new(-2.5,k,c,m);
                let initial=encode(&s);
                s.retarget(Tick(0),0.,4.25,60);
                s.retarget(Tick(now),phase,-1.5,60);
                let raw=encode(&s);
                assert_eq!(raw.len(),36);
                for end in 0..raw.len() {
                    assert!(decode::<Spring>(&raw[..end]).is_err());
                }
                assert_eq!(decode::<Spring>(&raw).unwrap(),s);
                rows.extend(initial);
                rows.extend(raw);
            }
        }
    }
    emit("anchors",&rows,rows.len()/72);
}

fn spring_limits(){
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
    let base=Spring{value:1.,..Spring::new(0.,1.,0.,1.)};
    for bad in [Spring{value:f32::INFINITY,..base},Spring{velocity:f32::NEG_INFINITY,..base},
            Spring{damping:f32::INFINITY,..base},Spring{stiffness:f32::NEG_INFINITY,..base},
            Spring{mass:f32::INFINITY,..base},Spring{target:f32::INFINITY,..base}] {
        record(bad,2,0.,1);
    }
    for phase in [1.25,1.5,2.,-2.] {record(base,u64::MAX,phase,1);}
    // a=1/2, sqrt(a^2-k/m)=1/4, so 2*beta*t is exactly one half.
    for i in -10..=10 {
        record(Spring{stiffness:0.1875,damping:1.,velocity:i as f32*0.25,..base},1,0.,1);
    }
    emit("limits",&rows,rows.len()/64);
}
