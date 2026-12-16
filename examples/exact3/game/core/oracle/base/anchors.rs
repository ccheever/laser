#![allow(dead_code)]
use exact_game_core::{Data, Player, Pointer, PointerPhase, Ray, data::{DecodeError,Reader,Writer}};
include!("anchor_types.rs");
use contacts::{Anchors,ContactSlot};
#[derive(Default)]
struct Fixture { anchors: Anchors }

fn main() {
    // Primary, two logical slots, multiple players and full-width view keys.
    // 2 denotes the legacy primary input. Phase 0..3 follows PointerPhase.
    let mut cases = vec![
        (0u8,3u32,0u32,1u32,true), (1,9,2,0,true), (1,9,2,0,false),
        (0,3,1,0,false), (0,3,0,0,true), (0,3,0,0,false),
        (0,3,1,1,true), (0,3,0,1,false), (0,3,0,2,false),
        (0,3,1,3,true), (0,3,1,2,true), (1,9,2,3,false),
        (255,u32::MAX,1,0,true), (0,0,0,0,true), (0,0,0,2,true),
        (255,u32::MAX,1,3,false),
    ];
    for phase in [0,1,2] {
        for j in 0..16 {
            let i=if phase==0 {15-j} else {j};
            cases.push(((i/8) as u8,(i%8)/2,i%2,phase,i%3!=0));
        }
    }
    for phase in [0,1,3] {
        for i in [3,0,7,9] { cases.push((1,i,2,phase,true)); }
    }
    let mut sim=Fixture::default();
    for (i,(pl,view,s,p,owned)) in cases.into_iter().enumerate() {
        let player=Player(pl);
        let phase=[PointerPhase::Down,PointerPhase::Move,PointerPhase::Up,PointerPhase::Cancel][p as usize];
        let ray=(i%2==0).then_some(Ray{origin:[-1,2,3],direction:[4,5,-6]});
        let x=if i==0 {i32::MIN} else {-(i as i32)-17};
        let y=if i==1 {i32::MAX} else {i as i32*41};
        let pointer=Pointer{position:[x,y],view_size:[800,600],view,phase,ray};
        for n in [u32::from(pl),view,s,p,u32::from(owned),x as u32,y as u32,u32::from(ray.is_some())] { eprintln!("{n}"); }
        let (seen,point)=if s==2 {
            sim.primary(player,pointer);
            (false,sim.anchors.primary.iter().find(|a| a.0==player && a.1==view).map(|a|a.2))
        } else {
            let slot=if s==0 {ContactSlot::First} else {ContactSlot::Second};
            (sim.anchors.admit(player,slot,pointer,owned),sim.anchors.slot_anchor(player,view,slot))
        };
        let mut writer=Writer::new();
        sim.anchors.write(&mut writer);
        let data=writer.into_bytes();
        let mut reader=Reader::new(&data);
        assert_eq!(Anchors::read(&mut reader).unwrap(),sim.anchors);
        reader.finish().unwrap();
        let sum=data.iter().fold(0u64,|h,x|h.wrapping_mul(257).wrapping_add(u64::from(*x)));
        let [ax,ay]=point.unwrap_or_default();
        for word in [u64::from(seen),u64::from(point.is_some()),u64::from(ax as u32),u64::from(ay as u32),
                     sim.anchors.primary.len() as u64,sim.anchors.slots.len() as u64,data.len() as u64,sum] {
            println!("{word}");
        }
    }
}
