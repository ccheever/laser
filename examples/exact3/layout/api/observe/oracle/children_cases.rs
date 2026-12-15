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
    let mut m=Bookmark::new(FragmentId(4),17);
    for (first,end) in [(5,6),(2,3),(2,8),(3,7),(0,usize::MAX)] {
        let (a,b)=m.dirty_range();
        m.changed(first,end);
        let (c,d)=m.dirty_range();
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
