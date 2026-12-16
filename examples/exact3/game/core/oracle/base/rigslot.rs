#![allow(dead_code)]
use exact_game_core::{Camera,Game,Identity,Input,Insets,Lens,Lifetime,Read,Rect,Registration,Revision,Rig,RigTick,Settings,Shot,Sim,Size,Tick,ViewId,World,math::Pose};
use std::sync::{Arc,atomic::{AtomicU32,Ordering}};
include!("rig_body.rs");

struct Empty;
impl Game for Empty {
    type Args=();
    fn registration()->Registration { Registration::new() }
    fn setup(_: &mut World,_:&()) {}
    fn tick(_: &mut World,_:&Input,_:&()) {}
}

#[derive(Default)]
struct Host {
    kept: KeptView,
    size: Size,
    safe_area: Insets,
    scale: f32,
    anchor_revision: Option<AnchorRevision>,
}
impl Host {
    fn validate_camera(&self,camera:Camera) {
        assert_eq!(camera.lens,Lens::orthographic(10.0));
    }
}
struct Visit<'a>{view:&'a mut Host}

fn main() {
    let mut sim=Sim::new::<Empty>((),1,Identity::default()).unwrap();
    let mut view=Host::default();
    let mut anchor=0u64;
    let mut keep=None;
    // op, advance, position, width, left inset, scale, dark, new anchor
    let turns=&[
        (0,0,0.,30.,0.,1.,0,0),
        (1,0,0.,30.,0.,1.,0,0),
        (1,0,0.,30.,0.,1.,0,0),
        (1,1,0.,30.,0.,1.,0,0),
        (4,0,0.,30.,0.,1.,0,0),
        (0,1,0.,0.,0.,1.,0,0),
        (0,0,0.,0.,0.,1.,0,0),
        (0,0,0.,31.,0.,1.,0,0),
        (5,0,0.,30.,0.,1.,0,0),
        (6,0,0.,30.,0.,1.,0,0),
        (2,1,-1.5,30.,0.,1.,0,0),
        (2,0,7.,30.,0.,1.,0,0),
        (2,0,8.,30.,1.,1.,0,0),
        (2,0,9.,30.,1.,2.,0,0),
        (2,0,10.,30.,1.,2.,1,0),
        (2,0,11.,30.,1.,2.,1,1),
        (2,0,12.,30.,1.,2.,1,0),
        (3,0,15.,30.,1.,2.,1,0),
        (3,0,13.,32.,1.,2.,1,0),
        (7,0,0.,32.,1.,2.,1,0),
        (1,1,0.,32.,1.,2.,1,0),
        (1,1,0.,32.,1.,2.,1,0),
    ];
    for &(op,advance,x,width,left,scale,dark,new_anchor) in turns {
        if advance!=0 { sim.step(advance); }
        view.size=Size{width,height:20.};
        view.safe_area.left=left;
        view.scale=scale;
        if new_anchor!=0 {
            view.anchor_revision=Some(AnchorRevision(Arc::new(())));
            anchor+=1;
        }
        let mut settings=Settings::default();
        settings.dark=dark!=0;
        let mut visit=Visit{view:&mut view};
        match op {
            1=>{visit.rig(Counter::default);}
            2=>visit.rig(||InsetRig::<false>(0.)).0=x,
            3=>visit.rig(||InsetRig::<true>(0.)).0=x,
            4=>keep=Some(view.kept.clone()),
            5=>view.kept=keep.take().unwrap(),
            6=>view.cut_rig(),
            7=>visit.clear_rig(),
            _=>(),
        }
        let read=sim.world();
        for word in [op,read.tick().0,u64::from(x.to_bits()),u64::from(width.to_bits()),u64::from(left.to_bits()),u64::from(scale.to_bits()),dark,anchor,read.revision().0] {
            eprintln!("{word}");
        }
        let shot=view.shot(&read,&settings);
        let mut kind=0;
        let mut position=0f32;
        if let Some(slot)=&mut view.kept.rig {
            if let Some(t)=slot.any().downcast_mut::<Counter>() {kind=1;position=t.position;}
            if let Some(t)=slot.any().downcast_mut::<InsetRig<false>>() {kind=2;position=t.0;}
            if let Some(t)=slot.any().downcast_mut::<InsetRig<true>>() {kind=3;position=t.0;}
        }
        for word in [kind,u64::from(position.to_bits()),u64::from(view.kept.cut),u64::from(shot.is_some()),shot.map_or(0,|s|u64::from(s.camera.pose.translation.x.to_bits())),u64::from(shot.is_some_and(|s|s.moving)),u64::from(shot.is_some_and(|s|s.cut)),u64::from(view.kept.shot.is_some_and(|s|s.moving)),view.kept.tick.map_or(u64::MAX,|t|t.0)] {
            println!("{word}");
        }
    }
}
