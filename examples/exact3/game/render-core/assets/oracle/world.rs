// The mock Plan has the three fields read by the unmodified Rust
// GeometryViews code. Its map, set, counters and transitions are real.
mod frame {
    pub struct Batch { pub geometry:u32, pub scope:Option<u32>, pub live:bool }
    impl Batch { pub fn emits(&self)->bool { self.live } }
    pub struct Plan { pub producer:usize, pub batches:Vec<Batch> }
}
mod original_world {
    use exact_game_core::{ViewId,data::{KeyMap,KeySet,PackKey}};
    use super::{frame::{Batch,Plan},k};
    #[derive(Default)]
    pub(crate) struct RenderCounters {
        geometry_user_visits:u64, geometry_user_set_ops:u64, geometry_user_sets:[u64;2],
    }
    include!(concat!(env!("OUT_DIR"), "/world.rs"));

    pub fn compare(limit:usize) -> usize {
        let mut seed=0x8fca4731u32;
        let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
        let mut stock=WorldViews{tracking:true,..Default::default()};
        let mut world=k::RcAssetsWorld{tracking:1,..Default::default()};
        let mut seats=[k::RcAssetsSeat::default();8];
        let mut draws=[0;64];
        let mut owners=[k::RcAssetsOwner::default();16];
        let mut ids=[0;72];
        let mut ran=0;
        for step in 0..limit {
            let id=next()>>29;
            let id=if id==7{u32::MAX}else{id};
            let view=ViewKey(ViewId(id));
            let mut c=RenderCounters::default();
            let forget=next()>>29==0;
            let keep=next()>>28==0;
            let rebuild=next()>>28==1;
            let mut now=[0;12];
            let mut n=0;
            if forget {
                stock.forget(view,keep,&mut c);
            } else {
                let mut plans=Vec::new();
                for p in 0..2 {
                    let mut batches=Vec::new();
                    for _ in 0..next()%6 {
                        let b=Batch{geometry:next()>>30,scope:(next()>>30==0).then_some(1),live:next()>>30!=0};
                        n=k::rc_assets_draw(&mut now,n,p,b.geometry,b.live,b.scope.is_some()).unwrap();
                        batches.push(b);
                    }
                    plans.push(Plan{producer:p as usize,batches});
                }
                stock.update(view,&[plans],[rebuild,keep],&mut c);
            }
            let now=&now[..n as usize];
            assert!(k::rc_assets_world(&mut world,&mut seats,&mut draws,&mut owners,&mut ids,
                id,now,forget,rebuild,keep).unwrap(),"world step {step} id {id} {now:?}");
            #[cfg(debug_assertions)]
            assert_eq!((world.visits,world.ops,[world.made,world.freed]),
                (c.geometry_user_visits,c.geometry_user_set_ops,c.geometry_user_sets),"counters step {step} id {id} {now:?}");
            let span=k::rc_assets_saved(&seats,world.seats,id).unwrap();
            let expected=stock.drawn(view);
            assert_eq!(span!=u64::MAX,expected.is_some(),"recorded step {step}");
            if let Some(pairs)=expected {
                let a=(span>>32) as usize;
                let got=&draws[a..a+span as u32 as usize];
                assert!(got.iter().copied().eq(pairs.iter().map(|&(p,g)|(p as u64)<<32|g as u64)),"draws step {step}");
            }
            let p=next()>>31;
            let g=next()>>30;
            let mut scopes=KeySet::new();
            stock.wake(p,g,&mut scopes);
            let mut count=0;
            for cursor in 0..=8 {
                let v=k::rc_assets_scope(&world,&owners,&ids,p,g,cursor).unwrap();
                if v==4294967297 {break;}
                assert!(v<=u32::MAX as u64 && scopes.contains(ScopeKey(Some(ViewId(v as u32)))),"wake step {step} p {p} g {g} id {v}");
                count+=1;
            }
            assert_eq!(count,scopes.len(),"scope count step {step}");
            ran+=1;
        }
        ran
    }
}
