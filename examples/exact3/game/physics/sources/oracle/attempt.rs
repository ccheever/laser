// A separate example leaves the original library and its tests unchanged.
use exact_game_core::{Game, Identity, Input as Tick, Sim, World};
use exact_game_physics_3d::{initialize, Limits, Registration, StepError};
use exact_game_physics_sources::*;
use std::fmt::Write;

struct Scene;
impl Game for Scene {
    type Args = ();
    fn registration() -> Registration {
        exact_game_physics_3d::sources::register(Registration::new())
    }
    fn setup(w: &mut World, _: &()) {
        initialize(w, None);
    }
    fn tick(_: &mut World, _: &Tick, _: &()) {}
}
fn main() {
    let mut text = String::new();
    let mut sim = Sim::new::<Scene>((), 0, Identity::default()).unwrap();
    sim.edit(|w|{
        let owner=w.spawn(());
        let mut layer=tiles::Layer::default();
        layer.set([0,0],tiles::Cell{tile:1,flags:tiles::SOLID});
        let mut edits=TileEdits::of(&layer);
        let mut watch=TileWatch::default();
        watch.observe(owner,&layer,&mut edits).unwrap();
        let mut binding=Binding{collider:owner,root:None,on:1,touches:1,friction:0.,restitution:0.};
        let mut credit=Budget::new(1000,1<<20);
        let mut installed=false;
        for (i,limit) in [255,256,1279,1280,8192,8192,8192].into_iter().enumerate(){
            if i==2 {
                layer.set([0,0],tiles::Cell::EMPTY);
                watch.observe(owner,&layer,&mut edits).unwrap();
            }
            let snapshot=w.try_resource::<Obstacles>().map(|s|exact_game_data::encode(&*s));
            if i==5 {binding.friction=0.5;}
            w.insert_resource(Limits{max_scratch_bytes:limit,..Limits::default()});
            let mut inputs=[Input::Tiles{binding,motion:SourceMotion::Fixed,layer:&layer,edits:&mut edits,watch:&watch}];
            let result=Attempt::<Receipt>::revise(w,&inputs,credit,false,|_,_,_|Ok(()));
            writeln!(text,"pub fn test_ps_rust_attempt_{i}() -> bool:\n\tvar s: FixedArray[u64, 9]=fixed_new()\n\tvar k: FixedArray[u64, 1]=fixed_new()\n\tvar t: FixedArray[u32, 1]=fixed_new()\n\tt[0]=2\n\tlet start=ps_begin(limit: {limit}, inputs: 1, old: {}, edit state: s.as_mut_slice())",u32::from(installed)).unwrap();
            if let Err(Refusal::Physics(StepError::Capacity{required,..}))=&result {
                if *required==256 {
                    writeln!(text,"\treturn start==2 and s[6]=={required}").unwrap();
                    continue;
                }
            }
            writeln!(text,"\tif start!=0: return false").unwrap();
            for code in [3,4] {
                writeln!(text,"\tif ps_revise(keys: k.as_slice(), tags: t.as_slice(), planar: false, edit state: s.as_mut_slice())!={code}: return false").unwrap();
            }
            match result {
                Err(Refusal::Physics(StepError::Capacity{required,..}))=>{
                    writeln!(text,"\treturn ps_change(edit state: s.as_mut_slice())==2 and s[6]=={required}").unwrap();
                    assert_eq!(snapshot,w.try_resource::<Obstacles>().map(|s|exact_game_data::encode(&*s)));
                }
                Err(e)=>panic!("{e:?}"),
                Ok(a)=>{
                    let r=&a.revisions[0];
                    let count=r.changes.len();
                    for _ in 0..count {writeln!(text,"\tif ps_change(edit state: s.as_mut_slice())!=0: return false").unwrap();}
                    writeln!(text,"\tif ps_stage(count: {count}, edit state: s.as_mut_slice())!=0: return false").unwrap();
                    let same=r.previous.is_some_and(|p|p.2==r.kept.binding);
                    let before=credit.used(rigid::Charge::Visits);
                    let after=a.budget.used(rigid::Charge::Visits);
                    writeln!(text,"\tlet flags=ps_revision(known: {installed}, prior: {installed}, same_root: true, same_binding: {same}, same_motion: true, before: {before}, after: {after})\n\tif ((flags&1)!=0)!={} or ((flags&2)!=0)!={}: return false\n\tif ps_finish(flags:, edit state: s.as_mut_slice())!={}: return false\n\treturn ps_revise(keys: k.as_slice(), tags: t.as_slice(), planar: false, edit state: s.as_mut_slice())==0",r.replaced,r.material_changed,a.dirty).unwrap();
                    a.commit(w,&mut inputs,&mut credit);
                    assert!(w.try_resource::<Obstacles>().unwrap().receipt(owner).is_some());
                    installed=true;
                }
            }
        }
        let a=Attempt::<Receipt>::revise(w,&[],credit,false,|_,_,_|Ok(())).unwrap();
        writeln!(text,"pub fn test_ps_rust_omitted() -> bool:\n\tvar s: FixedArray[u64, 9]=fixed_new()\n\tif ps_begin(limit: 8192, inputs: 0, old: {}, edit state: s.as_mut_slice())!=0: return false\n\treturn (s[7]!=0)=={}",a.removed.len(),a.dirty).unwrap();
    });
    std::fs::write(std::env::var_os("PS_ATTEMPT").unwrap(), text).unwrap();
}
