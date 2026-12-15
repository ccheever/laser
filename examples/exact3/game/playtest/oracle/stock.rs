use exact_game_playtest::*;
use std::fmt::Write;

fn emit(group: &str, data: &[u8]) {
    let mut s=String::new();
    for b in data {write!(s,"{b:02x}").unwrap();}
    println!("{group} {s}");
}

fn codec(src:&[u8], decode:bool) {
    let mut row=vec![decode as u8];
    let res=if decode {
        base64_decode(std::str::from_utf8(src).unwrap())
    } else {Ok(base64_encode(src).into_bytes())};
    let (err,data)=match res {
        Ok(v)=>(0,v),
        Err(PlaytestError::InputRefused(m))=>(match &m[..] {
            "invalid base64 length"=>2,
            "invalid base64 character"=>3,
            "invalid base64 padding"=>4,
            _=>panic!("{m}")
        },Vec::new()),
        _=>panic!()
    };
    row.push(err);
    row.extend((src.len() as u32).to_le_bytes());
    row.extend(src);
    row.extend(data);
    emit("codec",&row);
}

fn main() {
    looks();
    let fixture=include_str!(concat!(env!("PLAYTEST"),"/tests/stdio_and_interop.rs"));
    let corrupt=fixture.split("base64_encode(b\"").nth(1).unwrap().split('"').next().unwrap();
    codec(corrupt.as_bytes(),false);
    for s in ["","AAAA","x","/w==","AB==CD==","azD=","\r\nY Q=\t=","aa=a","=aaa","a=aa","aa!!","aaa!","!","éé","\x0bxxx"]{
        codec(s.as_bytes(),true);
    }
    let mut seed=0x5eedu32;
    for n in 0..32 {
        let v:Vec<_>=(0..n).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed>>24) as u8}).collect();
        codec(&v,false);
        codec(base64_encode(&v).as_bytes(),true);
    }
}

mod types { pub use exact_game_playtest::*; }
mod wire { include!("adapter/looks.rs"); }
mod original {
    include!(concat!(env!("WORK"),"/actionability.rs"));
}
fn looks() {
    use exact_game_core::{Entity,Owner};
    use std::rc::Rc;
    let mut snap:LookSnapshot=include!(concat!(env!("WORK"),"/snapshot.rs"));
    let targets:Vec<_>=snap.seen.iter().map(|s|s.owner.clone()).collect();
    for mode in 0..7{
        for target in std::iter::once(None).chain(targets.iter().map(Some)){
            let cap=[128,1,0,4,10,9,10][mode];
            let (rows,truncated)=match target{
                Some(t)=>(original::resolve_owner_actionability(&snap,t).into_iter().collect(),false),
                None=>original::group_owner_actionability(&snap,cap)
            };
            let src=wire::pack(&snap,if target.is_some(){1}else{cap},target);
            let mut row=(src.len() as u32).to_le_bytes().to_vec();
            row.extend(src);
            row.extend((truncated as u32).to_le_bytes());
            for v in rows{
                let index=snap.seen.iter().position(|s|s.owner==v.owner).unwrap();
                row.extend((index as u32).to_le_bytes());
                let flags=v.actionable as u32|((v.occlusion_checked as u32)<<1)|((v.occluded as u32)<<2);
                row.extend(flags.to_le_bytes());
                for x in v.rect_px.into_iter().chain(v.action_point_px.unwrap_or_default()){row.extend(x.to_le_bytes());}
                row.extend((v.occluded_by.len() as u32).to_le_bytes());
                let mut covers=snap.seen.iter().flat_map(|s|&s.occluded_by).enumerate();
                for pair in v.occluded_by{
                    row.extend((covers.find(|(_,p)|**p==pair).unwrap().0 as u32).to_le_bytes());
                }
            }
            emit("owners",&row);
        }
        match mode{
            0=>{snap.seen[1].visible_point_px=Some([f32::NAN,1.]);snap.seen[1].rect_px=[-20.,-50.,300.,250.];}
            1=>{snap.seen[1].visible_pixels=Some(0);snap.seen[1].occluded_by.push((targets[2].clone(),123));}
            2=>{snap.seen[0].visible_pixels=None;snap.seen[1].visible_pixels=None;snap.seen[4].rect_px=[2.,4.,2.,5.];}
            3=>{snap.seen[0].visible_pixels=Some(1);snap.seen[0].visible_point_px=Some([17.,21.]);}
            4=>{snap.seen[0].rect_px=[f32::INFINITY,1.,2.,3.];snap.seen[0].visible_point_px=None;}
            _=>snap.seen.clear()
        }
    }
}
