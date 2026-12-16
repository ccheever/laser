use exact_game_foresight::*;
use exact_game_math::{Pose,Vec3};
fn main(){
    // Check the public result of max(-0, +0), including the alternating sign.
    for (shake, gain) in [(-0.0f32,0.5f32),(-0.0,-0.0),(0.0,-0.0),(f32::NAN,0.5),(0.5,f32::NAN)] {
        let mut tracker = HitstopPoseTracker::new();
        let impact = Pose {translation:Vec3::new(-0.,-0.,-0.), ..Pose::IDENTITY};
        tracker.trigger(impact,2,std::hint::black_box(shake),gain);
        for step in 0..2 {
            let (frame,duck)=tracker.sample_frame(Pose::IDENTITY);
            let bits=|x:f32| if x.is_nan(){f32::NAN.to_bits()}else{x.to_bits()};
            let t=frame.translation;
            println!("fs_zero_frame(shake: {},gain: {},step: {step},x: {},y: {},z: {},duck: {})",
                     shake.to_bits(),gain.to_bits(),bits(t.x),bits(t.y),bits(t.z),bits(duck));
        }
    }
    carry_reasons();
    moments();
    schedule::cases();
    line::check();
    let mut seed=91u32;
    for (frames,shake,gain) in [(5,0.05,0.35),(4,0.02,0.4),(0,2.,0.),(3,-1.,-1.),(2,1.,2.),(7,0.1,0.7)] {
        let mut t=HitstopPoseTracker::new();
        let impact=Pose{translation:Vec3::new(2.,3.,4.),..Pose::IDENTITY};
        t.trigger(impact,frames,shake,gain);
        for step in 0..=frames {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let x=if frames==5 {if step==5 {40.} else {2.+(step+1) as f32*5.}} else {seed as f32};
            let live=Pose{translation:Vec3::new(x,3.,4.),..Pose::IDENTITY};
            let (p,g)=t.sample_frame(live);
            println!("fs_frame(n: {frames}, shake: {}, gain: {}, step: {step}, x: {}, a: {}, b: {}, duck: {}, active: {})",
            shake.to_bits(),gain.to_bits(),x.to_bits(),p.translation.x.to_bits(),p.translation.y.to_bits(),g.to_bits(),t.is_active());
        }
    }
}
fn lit(a:&[u8])->String {format!("b\"{}\"",a.iter().map(|x|format!("\\x{x:02x}")).collect::<String>())}
include!(concat!(env!("S"),"/crc.rs"));
fn moments(){
    use exact_game_core::{Identity,Tick};
    let id=Identity{logic:11,content:22};
    let m=PlayableMoment{identity:id,tick:Tick(5),save_bytes:vec![1,2,3,4]};
    let mut png=encode_playable_png(1,1,&[0,0,0,255],&m).unwrap();
    println!("fs_picture(png: {}, injected: {})",lit(&png),lit(&inject_moment_into_png(&png,&m).unwrap()));
    let check=|p:&[u8],logic:u64|{
        use MomentRefusal::*;
        let (code,arg)=match decode_playable_png(p,Some(Identity{logic,content:22})){
            Ok(_)=>(0,0u64),Err(NotPng)=>(1,0),Err(TruncatedChunk)=>(2,0),Err(CorruptCrc{chunk})=>(3,u32::from_be_bytes(chunk) as u64),
            Err(NoMomentChunk)=>(4,0),Err(InvalidMagic)=>(5,0),Err(UnsupportedVersion{found})=>(6,found.into()),Err(IdentityMismatch{found,..})=>(8,found.logic),other=>panic!("{other:?}")};
        println!("fs_decode_case(png: {}, logic: {logic}, code: {code}, arg: {arg})",lit(p));
    };
    // Compare envelope errors right at the minimum header length, including
    // a valid zero-length save and an understated declared length.
    for (len,declared,content) in [(33usize,0u32,22u64),(34,0,22),(34,1,22),(35,0,22),(35,1,22),(34,0,23)] {
        let mut envelope=png[41..79].to_vec();
        envelope[30..34].copy_from_slice(&declared.to_be_bytes());
        envelope[14..22].copy_from_slice(&content.to_be_bytes());
        envelope.truncate(len);
        let mut input=png[..8].to_vec();
        input.extend((len as u32).to_be_bytes());
        input.extend(b"exAc");
        input.extend(&envelope);
        input.extend(crc32(&[b"exAc",&envelope]).to_be_bytes());
        let (code,n)=match decode_playable_png(&input,Some(id)) {
            Ok(m)=>(0,m.save_bytes.len() as u64),
            Err(MomentRefusal::TruncatedChunk)=>(2,0),
            Err(MomentRefusal::IdentityMismatch{found,..})=>(8,found.content),
            other=>panic!("{other:?}")
        };
        println!("fs_header_case(png: {},code: {code},value: {n})",lit(&input));
    }
    // Obtain the first stored block length from the actual Rust encoder.
    for (w,h) in [(0,65534),(0,65535),(0,65536),(16385,1),(1,16385),(127,129)] {
        let rgba=vec![7; (w*h*4) as usize];
        let bytes=encode_playable_png(w,h,&rgba,&m).unwrap();
        let at=bytes.windows(4).position(|t| t==b"IDAT").unwrap()+7;
        let len=u16::from_le_bytes([bytes[at],bytes[at+1]]);
        println!("fs_block_size({})=={len}",rgba.len()+h as usize);
    }
    check(&png,11);
    check(&png,99);
    check(&[0u8;12],11);
    for n in [0,7,8,13,18,19,20,21,33,43,44,45,46,47,66] {check(&png[..n],11);}
    check(&[&png[..33],&png[png.len()-12..]].concat(),11);
    check(&[&png[..8],&[255,255,255,248,b'e',b'x',b'A',b'c',0,0,0,0]].concat(),11);
    for index in [41,46,74]{
        let mut invalid=png.clone();
        invalid[index]^=255;
        let crc=crc32(&[&invalid[37..79]]);
        invalid[79..83].copy_from_slice(&crc.to_be_bytes());
        check(&invalid,11);
    }
    png[42]^=255;
    check(&png,11);
}
mod line {
    use super::*;
    use exact_game_core::{World,Sim,Tick};
    include!(concat!(env!("S"),"/game.rs"));
    pub fn check(){
        let mut sim=Sim::new::<LineGame>((),1,Identity::default()).unwrap();
        let ckpt=sim.checkpoint();
        let entities:Vec<_>=sim.world().query::<&Mover>().iter().map(|(e,_)|e).collect();
        let key=|i:usize|((entities[i].index as u64)<<32)|entities[i].generation as u64;
        for mask in 0..4 {
            let diffs=butterfly_divergence(&ckpt,10,|b|b.edit(|w|{
                for i in 0..2 { if mask & (1<<i)!=0 {w.insert(entities[i],Mover{x:0.,vx:3.});} }
            }),|r|r.query::<&Mover>().iter().map(|(e,m)|(e,m.x.to_bits())).collect());
            let mut expect=[u64::MAX;2];
            for (slot,d) in diffs.iter().enumerate(){
                assert_eq!(d.first_tick.0,1);
                expect[slot]=((d.entity.index as u64)<<32)|d.entity.generation as u64;
            }
            println!("fs_diff_case(a: {},b: {},mask: {mask},n: {},x: {},y: {})",key(0),key(1),diffs.len(),expect[0],expect[1]);
        }
        for (limit,h,samples,pages) in [(2,20,10,100000),(3,12,8192,1),(3,12,5,7),(3,3,0,0),(2,0,5,0)] {
            let budget=ForesightBudget{branches:limit,horizon_ticks:h,max_trace_samples:samples,max_pages_copied:pages,..Default::default()};
            let candidates=vec![vec![];3];
            let sample=|r:&exact_game_core::Read<'_>|r.query::<&Mover>().iter().next().map(|(_,m)|Vec3::new(m.x,0.,0.));
            let serial=rollout_branches(&mut sim,&candidates,budget,sample).unwrap();
            let snapshot=sim.freeze();
            let parallel=rollout_branches_parallel::<LineGame>(&snapshot,&candidates,budget,2,&sample).unwrap();
            for (par,report) in [(false,serial),(true,parallel)] {
                let trace=report.branches.iter().map(|b|format!("\\x{:02x}\\x{:02x}",b.samples.len(),b.truncated as u8)).collect::<String>();
                println!("fs_roll(limit: {limit},h: {h},samples: {samples},pages: {pages},par: {par},trace: b\"{trace}\",total: {},copied: {},trunc: {})",report.total_samples,report.pages_copied,report.truncated)
            }
        }
        for capacity in [0,1,2,8]{
            let mut w=ScrubWindow::new(capacity);
            let mut sim=Sim::new::<LineGame>((),1,Identity::default()).unwrap();
            for _ in 0..4 {w.capture(&mut sim);sim.step(1);}
            for target in [0,1,2,3,4]{
                let tick=w.at_or_before(Tick(target)).map(|x|x.0.0).unwrap_or(u64::MAX);
                println!("fs_window(cap: {capacity},target: {target},n: {},tick: {tick})",w.len())
            }
        }
        let e=CarryEnvelope::pack(42,&7u32);
        for id in [42,73]{println!("fs_carry_accept(tag: 42,expected: {id})=={}",e.unpack::<u32>(id).is_ok())}
    }
}
mod schedule {
    use super::*;
    use exact_game_core::{InputEvent,InputKind,Player,Tick};
    include!(concat!(env!("S"),"/schedule.rs"));
    pub fn cases(){
        for offsets in [[3,1,3,0,4],[1,1,1,1,1],[6,5,4,3,2],[0,7,0,1,1]]{
            let events:Vec<_>=offsets.iter().enumerate().map(|(i,&at)|press_at(at,0,&i.to_string())).collect();
            let (sorted,counts)=order(&events);
            let order:Vec<u8>=sorted.iter().map(|s|match &s.event.kind{
                InputKind::Pressed(v)=>v.as_bytes()[0]-b'0',_=>unreachable!()
            }).collect();
            println!("fs_schedule_case(offsets: {},want: {},counts: {})",lit(&offsets.map(|i|i as u8)),lit(&order),lit(&counts));
        }
    }
}

fn carry_reasons(){
    use exact_game_core::Tick;
    let check=|code:u32,expected:u64,found:u64,detail:&str,msg:String|{
        println!("fs_reason_case(code: {code},expected: {expected},found: {found},detail: {},msg: {})",lit(detail.as_bytes()),lit(msg.as_bytes()));
    };
    for (expected,found) in [(0,1),(1,0),(u64::MAX,0xabcd),(0xabc0,u64::MAX)]{
        let e=CarryEnvelope::pack(found,&42u32);
        check(6,expected,found,"",e.unpack::<u32>(expected).unwrap_err());
    }
    let bad=CarryEnvelope{schema_tag:42,bytes:vec![]};
    let detail=exact_game_data::decode::<u32>(&bad.bytes).unwrap_err().to_string();
    check(7,0,0,&detail,bad.unpack::<u32>(42).unwrap_err());
    for tick in [0,1,100,u64::MAX]{
        let e=ScrubWindow::new(1).land_with_carry(Tick(tick),"carry",bad.clone()).err().unwrap();
        check(8,tick,0,"",e);
    }
}
