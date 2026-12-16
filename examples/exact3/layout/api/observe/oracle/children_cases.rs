#[test]
fn child_vectors() {
    use super::obs_wire::trace;
    for (len,old,first,end) in [(0,0,1,2),(2,1,1,2),(2,3,2,3),(5,5,1,3),(256,256,0,0),
        (320,320,10,20),(320,320,320,320),(700,700,250,510),(20,30,25,99),(6,6,7,10),(220,220,200,100),(230,230,0,0)] {
        let mut tree=SimpleTree::default();
        let p=tree.insert(None,BoxStyle::default());
        let keys:Vec<_>=(0..len).map(|_|tree.insert(Some(p),BoxStyle::default())).collect();
        let mut j=LayoutJob::new(1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        let space=j.arena().intern_space(&ConstraintSpace::default(),&SubtreeDeps::default());
        let mut children=ChildList::default();
        for i in 0..old {
            let child=keys.get(i).copied().unwrap_or(p);
            let id=j.arena().insert(Fragment{node:child,key:(space,Epoch(1)),..Default::default()});
            children.push_retained(j.arena(),PlacedChild{fragment:id,offset:LayoutPoint::default()});
        }
        let id=j.arena().insert(Fragment{node:p,key:(space,Epoch(1)),children,..Default::default()});
        j.state.caches.cache_for(&j.state.arena,p).observed=Some(Box::new(ObservedNode{accepted:Some(id),run_serial:4,..Default::default()}));
        j.state.bookmarks.keep(&j.state.arena,p,id,4);
        j.state.bookmarks.get_mut(&p).unwrap().changed(first,end);
        for i in (0..len).rev() {
            j.state.bookmarks.overlay(&p,i);
            j.state.bookmarks.overlay(&p,i);
            let fresh=j.arena().insert(Fragment{node:keys[i],key:(space,Epoch(1)),..Default::default()});
            j.state.patched_live.insert(keys[i],(fresh,vec![]));
        }
        let read=Default::default();
        let mark=j.state.bookmarks.get(&p).unwrap();
        let request=SavedChildren{tree:j.tree(),state:&j.state,mark,node:p,space,read:&read};
        let mut polls=0;
        loop {
            polls+=1;
            assert!(polls<=10);
            if let Some(result)=request.placements() {
                let mut changed=0;
                let mut selected=[0u64;11];
                let mut positions=0;
                for i in 0..result.children.len() {
                    if result.children.get(i).unwrap().fragment==j.state.patched_live.get(&keys[i]).unwrap().0 {
                        changed+=1;
                        selected[i/64]|=1<<(i%64);
                        positions+=i as u64;
                    }
                }
                let mut record=vec![len as u64,old as u64,first as u64,end as u64,polls,result.first as u64,result.end as u64,
                    result.children.len() as u64,changed,positions];
                record.extend(selected);
                trace(3,&record);
                break;
            }
            let saved=read.take().expect("yielded with cursor");
            read.set(Some(saved));
        }
    }
    let mut table=Bookmarks::default();
    let job=LayoutJob::new(1,1,SimpleTree::default(),SolverRegistry::new(|_,_|unreachable!()));
    let node=NodeKey::default();
    table.keep(job.arena(),node,FragmentId(4),17);
    for (first,end) in [(5,6),(2,3),(2,8),(3,7),(0,usize::MAX)] {
        let (a,b)=table.get(&node).unwrap().dirty_range();
        table.get_mut(&node).unwrap().changed(first,end);
        let (c,d)=table.get(&node).unwrap().dirty_range();
        trace(4,&[a,b,first,end,c,d].map(|n|if n==usize::MAX {u64::from(u32::MAX)} else {u64::from(u32::try_from(n).unwrap())}));
    }
}

#[test]
fn wide_bookmark_vectors() {
    let mut jobs=Bookmarks::default();
    let j=LayoutJob::new(1,1,SimpleTree::default(),SolverRegistry::new(|_,_|unreachable!()));
    let node=NodeKey::default();
    jobs.keep(j.arena(),node,FragmentId(0),1);
    let max=u32::MAX as usize;
    jobs.get_mut(&node).unwrap().changed(max,max+1);
    assert_eq!(jobs.get(&node).unwrap().dirty_range(),(max,max+1));
    for i in [max,max+1,usize::MAX,0,max] {
        jobs.overlay(&node,i);
        assert!(jobs.get(&node).unwrap().overlays.contains(&i));
    }
    assert_eq!(jobs.get(&node).unwrap().overlays.len(),4);
    jobs.clear(j.arena());
    assert!(jobs.is_empty());
}

#[test]
fn retirement_vectors() {
    let j=LayoutJob::new(1,1,SimpleTree::default(),SolverRegistry::new(|_,_|unreachable!()));
    let arena=j.arena();
    let mut queue=arena.release_queue();
    let node=NodeKey::default();
    for n in [0,1,8,9,33] {
        for replace in [false,true] {
            let mut jobs=Bookmarks::default();
            jobs.keep(arena,node,FragmentId(0),1);
            for k in 0..n {jobs.overlay(&node,k);}
            if replace {jobs.keep(arena,node,FragmentId(1),2);} else {jobs.remove(arena,&node);}
            assert_eq!(queue.is_empty(),n<=8);
            assert_eq!(queue.drain(100),if n<=8 {0} else {n+1});
            assert!(queue.is_empty());
        }
    }
}

// Harvest actual cold borrows and slot transfers. One trace fits one
// replay row. Only the first live node has overlays in each sequence.
#[test]
fn cold_bookmark_vectors() {
    use super::obs_wire::trace;
    let j=LayoutJob::new(1,1,SimpleTree::default(),SolverRegistry::new(|_,_|unreachable!()));
    let registry=SolverRegistry::new(|_,_|unreachable!());
    for generation in [0,1,0x7fffffff] {
        let mut jobs=Bookmarks::default();
        let mut data=vec![0];
        let hi=1u64<<32;
        let max=u64::MAX;
        for (op,index,a,b) in [(4,3,5,0),(1,3,0,max),(2,3,hi,9),(4,3,max,0),
                (4,3,hi,0),(4,3,0,0),(4,3,hi,0),(2,3,3,max),(1,3,7,12),
                (4,3,1,0),(3,3,0,0),(3,3,0,0),(1,5,8,0),(1,3,9,10),(3,5,0,0)] {
            let node=NodeKey{index,generation};
            match op {
                1=>jobs.keep(j.arena(),node,FragmentId(a as u32),b),
                2=>jobs.get_mut(&node).unwrap().changed(a as usize,b as usize),
                3=>jobs.remove(j.arena(),&node),
                4=>jobs.overlay(&node,a as usize),
                _=>unreachable!(),
            }
            data[0]+=1;
            data.extend([op,super::obs_wire::key(node),a,b]);
            let mut memos=Default::default();
            let mut declined=Default::default();
            let mut pool=Default::default();
            let mut builtin=Default::default();
            let cold=crate::job::ColdContext::new(&mut memos,None,&mut declined,&mut pool,&mut builtin,
                &registry,None,None,false,Some(&jobs),None);
            if let Some(mark)=jobs.get(&node) {
                let prev=mark.fragment;
                let other=FragmentId(prev.0^1);
                assert!(cold.bookmark_dirty(node,other).is_none());
                assert!(cold.bookmark_overlays(node,other).is_none());
                let (first,end)=cold.bookmark_dirty(node,prev).unwrap();
                let keys=cold.bookmark_overlays(node,prev).unwrap();
                data.extend([1,prev.0 as u64,mark.serial,first as u64,end as u64,keys.len() as u64]);
                data.extend(keys.iter().map(|&k|k as u64));
            } else {
                assert!(cold.bookmark_overlays(node,FragmentId(0)).is_none());
                data.push(0);
            }
        }
        trace(6,&data);
    }
}

#[test]
fn page_reuse_vectors() {
    let j=LayoutJob::new(1,1,SimpleTree::default(),SolverRegistry::new(|_,_|unreachable!()));
    let mut jobs=Bookmarks::default();
    let key=|i| NodeKey{index:i,generation:9};
    for i in 0..65 {
        jobs.keep(j.arena(),key(i),FragmentId(i),i as u64);
        jobs.overlay(&key(i),i as usize);
    }
    for i in (0..65).step_by(2) {jobs.remove(j.arena(),&key(i));}
    for i in (0..65).step_by(2) {
        assert!(jobs.get(&key(i)).is_none());
        jobs.keep(j.arena(),key(i+100),FragmentId(i),u64::MAX);
        assert!(jobs.get(&key(i+100)).unwrap().overlays.is_empty());
    }
    for i in (1..65).step_by(2) {
        let m=jobs.get(&key(i)).unwrap();
        assert_eq!((m.fragment,m.serial),(FragmentId(i),i as u64));
        assert_eq!(m.overlays.iter().copied().collect::<Vec<_>>(),vec![i as usize]);
    }
    jobs.clear(j.arena());
    assert!(jobs.is_empty());
    assert_eq!(j.arena().release_queue().drain(200),65+32+1);
}

#[test]
fn ancestry_epoch_vectors() {
    use super::obs_wire::trace;
    let mut tree=SimpleTree::default();
    let parent=tree.insert(None,BoxStyle::default());
    let child=tree.insert(Some(parent),BoxStyle::default());
    let mut j=LayoutJob::new(1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
    let space=j.arena().intern_space(&ConstraintSpace::default(),&SubtreeDeps::default());
    let epoch=j.tree().epoch(parent);
    let accepted=j.arena().insert(Fragment{node:parent,key:(space,epoch),..Default::default()});
    for root in [false,true] {
        if root {j.state.accepted_roots.insert(parent,(space,Solver::Block,accepted));}
        for run in [0,1] {
            j.state.caches.cache_for(&j.state.arena,parent).observed=Some(Box::new(
                ObservedNode{accepted:Some(accepted),run_serial:run,..Default::default()}));
            for prior in [epoch.0^1,epoch.0] {
                let obs=ObservedNode{parent:Some(parent),parent_epoch:Epoch(prior),parent_run:run,..Default::default()};
                let step=observed_step(&j,child,&obs);
                let answer=j.asked_by_accepted_layout(child,&obs,false);
                trace(7,&[prior,run,epoch.0,(1<<32)|accepted.0 as u64,root as u64,step,answer as u64]);
                assert_eq!(answer,root && (run!=0 || prior==epoch.0));
            }
        }
    }
}

// Sparse overlays spend five units per new chunk. Retain the exact
// suspension indices, including the final call that consumes the tail.
#[test]
fn sparse_budget_vectors() {
    use super::obs_wire::trace;
    let mut tree=SimpleTree::default();
    let parent=tree.insert(None,BoxStyle::default());
    let keys:Vec<_>=(0..7000).map(|_|tree.insert(Some(parent),BoxStyle::default())).collect();
    let mut j=LayoutJob::new(1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
    let space=j.arena().intern_space(&ConstraintSpace::default(),&SubtreeDeps::default());
    let mut children=ChildList::default();
    for &node in &keys {
        let fragment=j.arena().insert(Fragment{node,key:(space,Epoch(1)),..Default::default()});
        children.push_retained(j.arena(),PlacedChild{fragment,offset:LayoutPoint::default()});
    }
    let id=j.arena().insert(Fragment{node:parent,key:(space,Epoch(1)),children,..Default::default()});
    j.state.caches.cache_for(&j.state.arena,parent).observed=Some(Box::new(
        ObservedNode{accepted:Some(id),run_serial:4,..Default::default()}));
    j.state.bookmarks.keep(&j.state.arena,parent,id,4);
    j.state.bookmarks.get_mut(&parent).unwrap().changed(6400,6400);
    let mut count=0;
    for n in [51,52,53,103,104,105,200] {
        for k in count..n {j.state.bookmarks.overlay(&parent,k*32);}
        count=n;
        let read=Default::default();
        let mark=j.state.bookmarks.get(&parent).unwrap();
        let request=SavedChildren{tree:j.tree(),state:&j.state,mark,node:parent,space,read:&read};
        let mut yields=Vec::new();
        while request.placements().is_none() {
            let saved=read.take().expect("missing suspension");
            yields.push(observed_next(saved.downcast_ref::<Saved>().unwrap()));
            assert!(yields.len()<5);
            read.set(Some(saved));
        }
        let mut record=vec![keys.len() as u64,6400,n as u64,32,yields.len() as u64];
        record.extend(&yields);
        trace(8,&record);
        if n==200 {assert_eq!(yields,[1664,3328,4992]);}
    }
}

#[test]
fn previous_child_vectors() {
    let mut tree=SimpleTree::default();
    let parent=tree.insert(None,BoxStyle::default());
    let child=tree.insert(Some(parent),BoxStyle::default());
    let mut j=LayoutJob::new(1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
    let space=j.arena().intern_space(&ConstraintSpace::default(),&SubtreeDeps::default());
    let id=j.arena().insert(Fragment{node:child,key:(space,j.tree().epoch(child)),..Default::default()});
    j.state.caches.cache_for(&j.state.arena,child).observed=Some(Box::new(
        ObservedNode{parent:Some(parent),parent_run:13,accepted:Some(id),..Default::default()}));
    for serial in [12,13] {
        let ctx=StepContext{prior:Some(ChildAnswers{serial,caches:&j.state.caches}),tree:j.tree(),
            arena:j.arena(),node:parent,key:None,child:None,child_proof:None,provisional:None,
            shaping:&[],inline_cache:None};
        assert_eq!(ctx.previous_child(child),(serial==13).then_some(id));
    }
}
