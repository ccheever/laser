// Keep the original allocation, binding, and filter methods intact. The
// surrounding store records the callbacks they issue in invocation order.
pub struct ScheduledPass;
mod frame {
    pub struct Plan { pub producer:usize, pub batches:Vec<Batch> }
    pub struct Batch { pub spans:u32 }
}
mod routing {
    use super::*;
    type Owner=u32;
    struct State { bounds:Vec<Box3>, ids:Vec<u32>, keep:bool, queued:Vec<u32> }
    impl State {
        fn queue(&mut self,i:u32) { self.queued.push(i); }
        // BOUND
    }
    struct Holder { table:Option<State>, events:Vec<u32> }
    impl Holder {
        fn find(&self,_:&(u32,Owner,u32))->Option<u32>{Some(1)}
        fn spatial_mut(&mut self)->Option<&mut State>{self.table.as_mut()}
        fn spatial(&self)->Option<&State>{self.table.as_ref()}
        fn invalidate_bound(&mut self,i:u32) { self.events.push(i); }
        fn subscribe_bound(&mut self,_:u32,added:bool) { self.events.push(2+added as u32); }
        fn filter_spans(&self,spans:&mut u32,_:&()) { *spans+=1; }
    }
    struct Records { store:Holder,scope:u32,renderer:u64,owner:u32 }
    impl Records {
        // REASSIGN
    }
    struct Slot { store:Holder }
    struct Renderer { slots:Vec<Slot> }
    impl Renderer {
        fn pass_planes(&self,_:&ScheduledPass,_:&[f32;16]) {}
        // PLANS
    }
    pub fn compare(seed:u32,i:u32,b:Box3) {
        let keep=i&1!=0;
        let installed=i&2!=0;
        let renderer=(u64::from(seed)<<32)|u64::from(i);
        let owner=seed>>3;
        let header=k::rc_registration_new(renderer,owner).unwrap();
        let from=if i&4==0 {u32::MAX} else {seed%3};
        let mut ids=[9,from,17];
        let mut table=State{bounds:vec![b;(seed%3) as usize],ids:ids.to_vec(),keep,queued:vec![]};
        let id=table.bound((renderer,owner),b.lo,b.hi);
        let registered=k::rc_spatial_registered(header,seed%3).unwrap();
        assert_eq!((id.0,id.1,id.2),(registered.renderer,registered.owner,registered.index));
        let bind=(i&8==0).then_some(id);
        let mut r=Records{store:Holder{table:Some(table),events:vec![]},scope:0,renderer,owner};
        r.bound_part(&7,17,bind);
        let edge=k::rc_spatial_reassign(&mut ids,1,bind.map_or(u32::MAX,|v|v.2)).unwrap();
        let state=r.store.spatial().unwrap();
        assert_eq!(state.ids,ids);
        assert_eq!(state.queued,if edge==0 {&[][..]} else {&[1][..]});
        assert_eq!(r.store.events,match edge {0=>&[][..],1=>&[1][..],2=>&[1,2][..],3=>&[1,3][..],_=>panic!()});
        if !installed {r.store.table=None}
        let scene=Renderer{slots:vec![Slot{store:r.store}]};
        let count=(seed>>13)%9;
        let batches=(0..count).map(|_|frame::Batch{spans:0}).collect();
        let mut plans=[vec![frame::Plan{producer:0,batches}]];
        scene.filter_plans(&[ScheduledPass],&[0.;16],&mut plans);
        let start=seed%17;
        let selected=k::rc_spatial_batches(k::RcPlan{producer:owner,batches:start,count},installed,keep).unwrap();
        assert_eq!((selected.producer,selected.batches),(owner,start));
        let mut calls=0;
        for (j,b) in plans[0][0].batches.iter().enumerate() {
            assert_eq!(b.spans,u32::from(j<selected.count as usize));
            calls+=b.spans;
        }
        assert_eq!(calls,selected.count);
    }
}
