// Use the original handler projection and reads_control on an isolated
// borrowed plan. Only the route_inputs fact is read by these two bodies.
mod plan {
    use exact_plan::{HandlersId, HandlersRow};
    #[derive(Default)]
    pub struct Facts {pub route_inputs: std::collections::BTreeSet<usize>}
    pub struct Plan<'a> {pub inner:&'a exact_plan::Plan, pub facts:Facts}
    impl std::ops::Deref for Plan<'_> {
        type Target=exact_plan::Plan;
        fn deref(&self)->&Self::Target {self.inner}
    }
    impl Plan<'_> {
        HANDLER_BODY
    }
}

fn paths(p:&mut exact_plan::Plan,fault:&str)->(usize,usize) {
    use exact_plan::{ArmsRange,ArmsRow,ArmsId,RegionsRow,RegionsId,RegionKind,ActionsId,HandlersRow};
    let mut paths=0;
    let mut events=0;
    let node=p.nodes.get(0).unwrap();
    let mut chain=None;
    for r in 0..128 {
        let expr=exact_plan::Code{offset:1,len:6};
        p.regions.push(RegionsRow{kind:RegionKind::Each,
            parent:if r==0 {Some(NodesId(0))} else {None},arm:chain,order:r,
            subject:expr,key:expr,arms:ArmsRange{start:r,len:1}});
        p.arms.push(ArmsRow{region:RegionsId(r)});
        chain=Some(ArmsId(r));
        p.nodes.to_mut()[1].arm=chain;
        let wrapper=plan::Plan{inner:p,facts:Default::default()};
        let actual=if fault=="parent" {skip_parent(&wrapper,1)} else {parent(&wrapper,1)};
        assert_eq!(actual,rust_parent(&wrapper,1),"parent at depth {}",r+1);
        let path=if fault=="arms" {skip_arms(&wrapper,1)} else {arms(&wrapper,1)};
        assert_eq!(path,rust_arms(&wrapper,1),"path at depth {}",r+1);
        paths+=1;
    }
    for event in EventKind::ALL {
        let mut n=node.clone();
        n.handlers.start=p.handlers.len() as u32;
        n.handlers.len=1;
        p.handlers.push(HandlersRow{event,action:ActionsId(0),args:Default::default()});
        for routed in [false,true] {
            let mut wrapper=plan::Plan{inner:p,facts:Default::default()};
            if routed {wrapper.facts.route_inputs.insert(n.handlers.start as usize);}
            let flags=if fault=="event_mask" {skip_event_mask(&wrapper,&n)} else {event_mask(&wrapper,&n)};
            assert_eq!(flags&11!=0,reads_control(&wrapper,&n),"{event:?} routed {routed}");
            events+=1;
        }
    }
    (paths,events)
}
