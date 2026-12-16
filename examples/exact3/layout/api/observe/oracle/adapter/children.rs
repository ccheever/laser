impl CompletedChildren<'_> {
    pub fn keep(self) {self.bookmarks.keep(self.arena,self.node,self.fragment,self.serial)}
}
impl crate::job::ActiveFrame {
    pub(crate) fn finished_children(&self,bookmarks:&mut Bookmarks,arena:&FragmentArena,fragment:FragmentId) {
        if k::la_active_frame_finished_children(self.run_serial).unwrap() {
            self.solver.finished_children(CompletedChildren{arena,bookmarks,node:self.node,fragment,serial:self.run_serial});
        }
    }
}
fn optional(x:u64)->Option<FragmentId> { (x>>32!=0).then(||FragmentId(x as u32)) }
impl StepContext<'_> {
    pub fn previous_child(&self,child:NodeKey)->Option<FragmentId> {
        let prior=self.prior.as_ref()?;
        let obs=prior.caches.observation(&child)?;
        let ep=obs.accepted.map_or(0,|id|self.arena.with(id,|f|f.key.1.0));
        optional(k::la_step_context_previous_child(&row(Some(obs)),key(self.node),prior.serial,ep,self.tree.epoch(child).0).unwrap())
    }
}
impl SavedChildren<'_> {
    pub fn placements(&self)->Option<ChildResume<'_>> {
        let arena=&self.state.arena;
        let children=self.tree.children(self.node);
        let mark=self.mark;
        let pending=self.read.take();
        check_frame(false,false,true,pending.is_some(),pending.as_ref().is_some_and(|c|c.is::<Saved>()));
        let mut saved:Box<Saved>=if let Some(c)=pending{c.downcast().unwrap()} else {
            let obs=self.state.caches.observation(&self.node)?;
            let accepted=row(Some(obs))[13];
            // The fragment loan is valid only after checking the observation.
            let mut c=[0;9];
            if !k::la_obs_begin(&mut c,accepted,obs.run_serial,mark.fragment.0,mark.serial,
                self.space.0,self.space.0,mark.first as u64,mark.end as u64,children.len() as u64,0).unwrap(){return None;}
            let old=arena.get(mark.fragment);
            if !k::la_obs_begin(&mut c,accepted,obs.run_serial,mark.fragment.0,mark.serial,
                old.key.0.0,self.space.0,mark.first as u64,mark.end as u64,children.len() as u64,old.children.len() as u64).unwrap(){return None;}
            let list=if k::la_obs_clone_list(children.len() as u64,old.children.len() as u64).unwrap(){old.children.clone()}else{old.children.prefix(arena,c[2] as usize)};
            Box::new(Saved{children:list,cursor:c})
        };
        loop {
            match mark.overlays.poll(&mut saved.cursor) {
                0=>return Some(ChildResume{tree:self.tree,arena,node:self.node,children:saved.children,first:saved.cursor[0] as usize,end:saved.cursor[1] as usize}),
                1=>{self.read.set(Some(saved));return None;}
                3=>return None,
                _=>{
                    let i=usize::try_from(saved.cursor[5]-1).unwrap();
                    let placed=arena.with(mark.fragment,|f|f.children.get(i).copied());
                    let child=children[i];
                    let actual=placed.map_or(0,|p|arena.with(p.fragment,|f|key(f.node)));
                    let patch=self.state.patched_live.get(&child).map_or(0,|p|(1<<32)|p.0.0 as u64);
                    let r=row(self.state.caches.observation(&child));
                    let reply=k::la_saved_children_resolve(placed.is_some(),actual,key(child),patch,key(self.node),mark.serial,&r).unwrap();
                    match reply>>32 {
                        2=>return None,
                        1=>saved.children.replace(arena,i,PlacedChild{fragment:FragmentId(reply as u32),..placed.unwrap()}),
                        _=>(),
                    }
                }
            }
        }
    }
}
fn check_frame(entering:bool,waiting:bool,frame:bool,reading:bool,typed:bool) {
    match k::la_obs_frame_refusal(entering,waiting,frame,reading,typed).unwrap() {
        0=>(),
        1=>panic!("a frame to enter"),
        2=>panic!("a frame that waits"),
        3=>panic!("placements being read"),
        _=>unreachable!(),
    }
}
impl crate::job::JobState {
    pub(crate) fn enter(&mut self,tree:&dyn LayoutTree,work:&mut crate::job::Work) {
        check_frame(true,false,!work.stack.is_empty(),false,false);
        let frame=work.stack.last_mut().unwrap();
        let node=frame.node;
        let mark=self.bookmarks.get(&node);
        let space=match frame.input {crate::job::CacheInput::Box(CacheKind::Layout,s,_)=>Some(s),_=>None};
        let mut state=[self.pass_serial,frame.run_serial];
        let mut polled=false;
        let mut resumed=false;
        loop {
            match k::la_job_state_enter(work.record_observations,space.is_some(),mark.is_some(),polled,
                work.resuming.get_mut().is_some(),resumed,mark.map_or(0,|m|m.serial),&mut state).unwrap() {
                0=>return,
                2=>{
                    resumed=frame.solver.resume(&SavedChildren{tree,state:self,mark:mark.unwrap(),node,space:space.unwrap(),read:&work.resuming});
                    polled=true;
                }
                _=>break,
            }
        }
        [self.pass_serial,frame.run_serial]=state;
        self.bookmarks.remove(&self.arena,&node);
        self.txn.isolated.remove(&node);
    }
    pub(crate) fn abandoned(&mut self)->Option<Box<crate::job::Work>> {
        let mut work=self.current.take();
        let waiting=work.as_mut().is_some_and(|w|w.resuming.get_mut().is_some());
        if k::la_job_state_abandoned(work.is_some(),waiting).unwrap()==2 {
            check_frame(false,true,work.as_ref().is_some_and(|w|!w.stack.is_empty()),false,false);
            self.bookmarks.remove(&self.arena,&work.as_ref().unwrap().stack.last().unwrap().node);
        }
        work
    }
}
impl LayoutJob {
    fn ask_step(&self,node:NodeKey,obs:&ObservedNode,isolating:bool)->u32 {
        let parent=obs.parent;
        let above=parent.and_then(|p|self.state.caches.observation(&p));
        let live=parent.is_some_and(|p|self.tree.contains(p))&&above.is_some();
        let ep=if live {self.tree.epoch(parent.unwrap()).0}else{0};
        let id=above.and_then(|o|o.accepted);
        k::la_layout_job_asked_by_accepted_layout(&row(Some(obs)),isolating,self.state.accepted_roots.contains_key(&node),
            live,ep,above.map_or(0,|o|o.run_serial),row(above)[13],id.map_or(0,|f|self.arena().with(f,|a|a.key.1.0))).unwrap()
    }
    pub(super) fn asked_by_accepted_layout<'a>(&'a self,mut node:NodeKey,mut obs:&'a ObservedNode,isolating:bool)->bool {
        loop {
            match self.ask_step(node,obs,isolating) {
                2=>{node=obs.parent.unwrap();obs=self.state.caches.observation(&node).unwrap();}
                x=>return x==1,
            }
        }
    }
    pub(super) async fn isolates(&self,mut node:NodeKey,slices:&LayoutCheckpoints)->bool {
        let mut walked=[0];
        while let Some(o)=self.state.caches.observation(&node) {
            match k::la_layout_job_isolates(&mut walked,self.ask_step(node,o,true)).unwrap() {
                3=>slices.charge().await,
                2=>(),
                x=>return x==1,
            }
            node=o.parent.unwrap();
        }
        false
    }
    pub(super) fn forget_parent_run(&mut self,node:NodeKey) {
        let obs=self.state.caches.observation(&node);
        let mut r=row(obs);
        if k::la_layout_job_forget_parent_run(if obs.is_some(){&mut r}else{&mut []}).unwrap() {
            self.save_observed_for_txn(node);
            *self.state.caches.observation_mut(&node).unwrap()=super::obs_wire::decode(&r);
        }
    }
    pub(crate) fn changed_leaf_membership(&mut self,mut child:NodeKey,added:bool) {
        while let Some(p)=self.tree.parent(child) {
            let action=k::la_layout_job_changed_leaf_membership(true,self.tree.deps(p).available_block,added).unwrap();
            self.child_changed(child);
            self.touch_local_with_undo(p);
            self.state.txn.mark_dirty(p);
            if action==1 {break;}
            child=p;
        }
    }
    pub(crate) fn child_changed(&mut self,child:NodeKey) {
        let live=self.tree.contains(child);
        let p=live.then(||self.tree.parent(child)).flatten();
        let empty=self.state.bookmarks.is_empty();
        let mark=p.and_then(|n|self.state.bookmarks.get_mut(&n));
        if k::la_layout_job_child_changed(empty,live,p.is_some(),mark.is_some()).unwrap() {
            let i=self.tree.child_index(child).unwrap();
            let (first,end)=child_range(i);
            mark.unwrap().changed(first,end);
        }
    }
}

// The Rust operation below follows -C overflow-checks independently
// of debug assertions. A checked overflow precedes any dirty edit.
fn child_range(i:usize)->(usize,usize) {
    let mut range=[0;2];
    if !k::la_obs_child_range(true,i as u64,&mut range).unwrap() || i==usize::MAX {
        let _=i+1;
    }
    (range[0] as usize,range[1] as usize)
}
