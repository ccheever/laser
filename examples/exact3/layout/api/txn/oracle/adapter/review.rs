impl LayoutJob {
    // Project one window. K returns the absolute first match or the
    // cursor of the next window. No whole-job key mirror is needed.
    #[track_caller]
    fn txn_root(roots:&[(NodeKey,ConstraintSpace,Solver)],node:NodeKey)->Option<usize> {
        let mut base=0;
        let mut keys=[0u64;256];
        for block in roots.chunks(keys.len()) {
            for (dst,(k,..)) in keys.iter_mut().zip(block) {
                *dst=(u64::from(k.index)<<32)|u64::from(k.generation);
            }
            let pos=txn_k::la_txn_find_root(&keys[..block.len()],node.index,node.generation,base).unwrap();
            if pos<base+block.len() as u64 {return Some(pos as usize);}
            base=pos;
        }
        None
    }

    fn txn_view(&self,node:NodeKey)->(u32,[u64;5]) {
        let root=self.state.accepted_roots.get(&node).map(|(s,k,f)|[s.0 as u64,k as u64,f.0 as u64]);
        let patch=self.state.patched_live.get(&node).map(|v|[v.0.0 as u64]);
        let obs=self.state.caches.observation(&node).map(|o|super::obs_wire::row(Some(o)));
        let mut view=[0;5];
        let flags=txn_k::la_txn_review_view(self.state.session,self.state.generation,super::obs_wire::key(node),
            root.as_ref().map_or(&[][..],|v|v.as_slice()),obs.as_ref().map_or(&[][..],|v|v.as_slice()),
            patch.as_ref().map_or(&[][..],|v|v.as_slice()),&mut view).unwrap();
        assert_ne!(flags&1,0);
        (flags,view)
    }

    async fn txn_review(&mut self, roots: &[(NodeKey,ConstraintSpace,Solver)], slices: &LayoutCheckpoints)
        -> Result<RevalidationResult,LayoutRefusal> {
        let mut out=RevalidationResult::default();
        let mut phase=[0;2];
        let mut heap=KHeap::default();
        let mut held=None;
        let mut failed=None;
        loop {
            let command=txn_k::la_txn_review_poll(&mut phase,!self.state.txn.retiring.is_empty(),
                roots.len() as u64,self.state.txn.dirty.len() as u64,
                heap.len() as u64,failed.is_some()).unwrap();
            let op=command&255;
            let dirty=if op==5 { self.state.txn.dirty.pop() } else { None };
            let pop=if op==7 { heap.pop() } else { None };
            if command&256!=0 {slices.charge().await;}
            match op {
                1 => for _ in 0..(command>>9) {self.retire_one(true);},
                2 => out.retired=core::mem::take(&mut self.state.txn.retired),
                3 => {
                    let (r,mut space,solver)=roots[phase[1] as usize-1].clone();
                    if !self.tree.contains(r) {continue;}
                    space.layout_root=true;
                    let id=self.state.arena.intern_space_for(&space,self.tree.deps(r),self.tree.hints(r));
                    let (flags,view)=self.txn_view(r);
                    let changed=txn_k::la_txn_changed(flags&2!=0,view[0] as u32,id.0,
                        view[1] as u32,solver as u32).unwrap();
                    self.state.arena.release_space(id);
                    if changed {self.state.txn.mark_dirty(r);}
                }
                4 => {
                    self.ensure_txn_turn();
                    let t=&mut self.state.txn;
                    heap=core::mem::take(&mut t.scratch_heap);
                    heap.clear();
                    heap.reserve(t.dirty.len());
                    let token=t.txn_token.as_deref().map_or(0,|v|core::ptr::from_ref(v).addr() as u64);
                    let key=txn_k::LaValidationKey{job:self.state.generation,session:self.state.session,transaction:token,iteration:self.tree.turn().0};
                    held=Some(HeldMarks{keys:[key],closed:false,arena:self.state.arena.clone(),queued:core::mem::take(&mut t.scratch_queued),
                        solved_roots:core::mem::take(&mut t.scratch_solved)});
                }
                5 => {
                    let node=dirty.unwrap();
                    if !self.tree.contains(node) {continue;}
                    let p=self.tree.parent(node);
                    if txn_k::la_txn_skip_new(self.state.txn.inserted(node),self.tree.epoch(node)==self.tree.turn(),
                        self.state.caches.observation(&node).is_some(),
                        p.is_some_and(|p|self.state.txn.dirty_set.contains(&p)),
                        p.is_some_and(|p|self.tree.epoch(p)==self.tree.turn()),
                        Self::txn_root(roots,node).is_some()).unwrap() {continue;}
                    if held.as_mut().unwrap().queued.insert(node) {
                        heap.push((self.depth_of(node,slices).await,node));
                    }
                }
                6 => self.state.txn.dirty_set.reclaim(&self.state.arena),
                7 => {
                    failed=self.txn_review_one(pop.unwrap().1,roots,slices,&mut out,&mut heap,held.as_mut().unwrap()).await.err();
                }
                8 => {
                    heap.clear();
                    let mut marks=held.take().unwrap();
                    marks.reclaim();
                    self.state.txn.scratch_heap=core::mem::take(&mut heap);
                    self.state.txn.scratch_queued=core::mem::take(&mut marks.queued);
                    self.state.txn.scratch_solved=core::mem::take(&mut marks.solved_roots);
                    self.state.txn.flushed_since_turn=true;
                    self.retire_isolated();
                }
                9 => return failed.map_or(Ok(out),Err),
                _ => unreachable!()
            }
        }
    }

    async fn txn_review_one(&mut self,node:NodeKey,roots:&[(NodeKey,ConstraintSpace,Solver)],
        slices:&LayoutCheckpoints,out:&mut RevalidationResult,heap:&mut KHeap,marks:&mut HeldMarks)
        -> Result<(),LayoutRefusal> {
        let root=Self::txn_root(roots,node).map(|i|&roots[i]);
        let live=self.tree.contains(node);
        let (flags,view)=self.txn_view(node);
        let parent=(flags&8!=0).then_some(NodeKey{index:view[3] as u32,generation:(view[3]>>32) as u32});
        let possible=live && root.is_none() && parent.is_some_and(|p| {
            txn_k::la_txn_candidate(flags&16!=0,flags&32!=0,self.tree.contains(p),
                self.tree.style(node).display==Display::None,marks.queued.contains(&p),
                self.tree.has_unread_keywords(node)).unwrap()
        });
        let route=txn_k::la_txn_review_node(live,root.is_some(),marks.solved_roots.contains(&node),possible).unwrap();
        if route==0 {return Ok(());}
        let mut row=[0;14];
        row[9]=out.nodes_revalidated.into();
        row[10]=out.full_roots.into();
        row[11]=out.short_circuits.into();
        if route==1 {
            marks.solved_roots.insert(node);
            self.touch_local_with_undo(node);
            let (_,mut space,solver)=root.unwrap().clone();
            space.layout_root=true;
            let old=(flags&2!=0).then_some(FragmentId(view[2] as u32));
            assert_eq!(txn_k::la_txn_review_begin(&mut row,1,true).unwrap(),1);
            let result=self.run_isolated(node,solver,QuestionKind::Layout(space.clone()),slices,out).await;
            let answer=match result {
                Ok(a)=>a,
                Err(e)=>return Self::txn_refusal(&mut row,true,0,e),
            };
            let FrameAnswer::Layout(id)=answer else {unreachable!()};
            let ticket=txn_k::la_txn_hold_root(&marks.keys,id.0).unwrap();
            assert_ne!(ticket,0);
            let id=FragmentId(ticket as u32);
            let answer=FrameAnswer::Layout(id);
            let _guard=HeldFragment(self.state.arena.clone(),id);
            assert_eq!(txn_k::la_txn_review_answer(&mut row,true,0,true,old.map_or(0,|f|f.0),id.0,
                self.state.last_root_run_serial,false,false,false,0).unwrap(),2);
            Self::txn_counts(&row,out);
            let (receipt,mut consumed)=ReceiptDiffJob::diff_with_patches(&self.state.arena,old,id,
                &self.state.patched_live,&self.state.patched_above,slices).await;
            let mut receipt=Some(receipt);
            let mut interned=None;
            let mut ops=txn_k::la_txn_publication(true,roots.len()==1,true,true,false,false,false).unwrap();
            while ops!=0 {
                match ops&255 {
                    1 => {consumed.push(node); self.consume_patched_live(core::mem::take(&mut consumed),slices).await;}
                    2 => {
                        let s=self.state.arena.intern_space_for(&space,self.tree.deps(node),self.tree.hints(node));
                        interned=Some(s);
                        self.save_accepted_root_for_txn(node);
                        self.state.arena.retain(id);
                        if let Some((s,_,f))=self.state.accepted_roots.insert(node,(s,solver,id)) {
                            self.state.arena.release_space(s);
                            self.state.arena.release(f);
                        }
                    }
                    3 => {
                        self.save_legacy_accepted_for_txn();
                        self.state.arena.retain(id);
                        if let Some(f)=self.state.accepted.replace(id) {self.state.arena.release(f);}
                    }
                    4 => self.record_observation(None,node,solver,CacheInput::Box(CacheKind::Layout,
                        interned.unwrap(),self.tree.epoch(node)),answer,(row[6]!=0).then_some(row[6])),
                    5 => out.receive(heap.len(),(node,true,receipt.take().unwrap())),
                    _ => unreachable!()
                }
                ops>>=8;
            }
            return Ok(());
        }
        let isolated=route==2 && self.isolates(node,slices).await;
        self.touch_local_with_undo(node);
        if isolated {
            let questions=self.state.caches.observation(&node).unwrap().questions.clone();
            let mut action=txn_k::la_txn_review_begin(&mut row,questions.len().try_into().unwrap(),false).unwrap();
            let mut updated=HeldAnswers{arena:self.state.arena.clone(),
                keys:[txn_k::LaValidationKey{iteration:txn_pack(node),..marks.keys[0]}],
                rows:[txn_k::LaHeldAnswer::default();6],questions:questions.len(),views:Vec::with_capacity(questions.len())};
            let style=self.tree.style(node).clone();
            let epoch=self.tree.epoch(node);
            while action==1 {
                let (solver,old)=&questions[row[1] as usize];
                let (kind,question,prior)=match old {
                    ObservedAnswer::Layout{space,fragment} => (0,QuestionKind::Layout(self.state.arena.space(*space)),Some(*fragment)),
                    ObservedAnswer::Measure{space,fragment} => (1,QuestionKind::Measure(self.state.arena.space(*space)),Some(*fragment)),
                    ObservedAnswer::Intrinsic(a) => {let mut i=a.input; i.epoch=epoch; (2,QuestionKind::Intrinsic(i),None)}
                };
                let answer=match self.run_isolated(node,*solver,question,slices,out).await {
                    Ok(a)=>a,
                    Err(e)=>return Self::txn_refusal(&mut row,false,kind,e),
                };
                let fresh=match answer {FrameAnswer::Layout(id)=>Some(id), _=>None};
                let equal=match (old,answer) {
                    (ObservedAnswer::Intrinsic(a),FrameAnswer::Intrinsic(s))=>s==a.sizes,
                    (_,FrameAnswer::Layout(f))=>prior.is_some_and(|p|self.state.arena.with_pair(p,f,|a,b|parent_summary_eq(&style,a,b))),
                    _=>false
                };
                action=txn_k::la_txn_review_answer(&mut row,false,kind,fresh.is_some(),
                    prior.map_or(0,|f|f.0),fresh.map_or(0,|f|f.0),self.state.last_root_run_serial,equal,
                    !self.tree.children(node).is_empty(),self.state.patched_above.contains_key(&node),0).unwrap();
                Self::txn_counts(&row,out);
                if action==4 {
                    if row[7]!=0 { self.state.txn.isolated.insert(node,(fresh.unwrap(),row[6])); }
                    if let Some(f)=fresh { self.state.arena.release(f); }
                    break;
                }
                let entry=match (old,answer) {
                    (ObservedAnswer::Layout{space,..},FrameAnswer::Layout(fragment)) => {
                        self.state.arena.retain_space(*space); ObservedAnswer::Layout{space:*space,fragment}
                    }
                    (ObservedAnswer::Measure{space,..},FrameAnswer::Layout(fragment)) => {
                        self.state.arena.retain_space(*space); ObservedAnswer::Measure{space:*space,fragment}
                    }
                    (ObservedAnswer::Intrinsic(a),FrameAnswer::Intrinsic(sizes)) => {
                        let mut input=a.input; input.epoch=epoch;
                        ObservedAnswer::Intrinsic(alloc::rc::Rc::new(IntrinsicAnswer{input,sizes}))
                    }
                    _=>unreachable!()
                };
                updated.push(*solver,entry);
            }
            if action==2 || action==3 {
                let id=FragmentId(row[5] as u32);
                let (mut receipt,mut consumed)=if action==2 {
                    let (r,c)=ReceiptDiffJob::diff_with_patches(&self.state.arena,Some(FragmentId(row[4] as u32)),id,
                        &self.state.patched_live,&self.state.patched_above,slices).await;
                    (Some(r),c)
                } else {(None,Vec::new())};
                let mut ops=txn_k::la_txn_publication(false,false,action==2,receipt.as_ref().is_some_and(|r|!r.ops.is_empty()),
                    !consumed.is_empty(),self.txn_view(node).0&4!=0,self.tree.has_measured_leaf(node)).unwrap();
                while ops!=0 {
                    match ops&255 {
                        1=>self.consume_patched_live(core::mem::take(&mut consumed),slices).await,
                        5=>out.receive(heap.len(),(node,false,receipt.take().unwrap())),
                        6=>self.record_patched_live(node,id,parent,slices).await,
                        7=>{
                            self.save_observed_for_txn(node);
                            let obs=self.state.caches.observation_mut(&node).unwrap();
                            let standing=obs.standing;
                            obs.clear_questions(&self.state.arena);
                            obs.questions=updated.take();
                            obs.standing=standing;
                            if row[6]!=0 {obs.run_serial=row[6];}
                            if row[3]!=0 {
                                self.state.arena.retain(id);
                                if let Some(old)=obs.accepted.replace(id) { self.state.arena.release(old); }
                            }
                        }
                        8=>self.mark_patched_ancestors(node,parent,slices).await,
                        _=>unreachable!()
                    }
                    ops>>=8;
                }
                return Ok(());
            }
            assert_eq!(action,4);
        }
        let tree=self.tree.parent(node);
        let mut ops=txn_k::la_txn_escalate(parent.is_some(),
            parent.is_some_and(|p|self.tree.contains(p)),tree.is_some_and(|p|self.tree.contains(p))).unwrap();
        let mut selected=None;
        while ops!=0 {
            match ops&255 {
                1=>selected=parent,
                2=>selected=tree,
                3=>self.child_changed(node),
                4=>self.touch_local_with_undo(selected.unwrap()),
                5=>{
                    let p=selected.unwrap();
                    if marks.queued.insert(p) {heap.push((self.depth_of(p,slices).await,p));}
                }
                _=>unreachable!()
            }
            ops>>=8;
        }
        Ok(())
    }

    fn txn_counts(row:&[u64;14],out:&mut RevalidationResult) {
        out.nodes_revalidated=row[9].try_into().unwrap();
        out.full_roots=row[10].try_into().unwrap();
        out.short_circuits=row[11].try_into().unwrap();
    }

    fn txn_refusal(row:&mut [u64;14],root:bool,kind:u32,error:LayoutRefusal)
        -> Result<(),LayoutRefusal> {
        // Token one owns the one pending provider error, including its payload.
        let action=txn_k::la_txn_review_answer(row,root,kind,false,0,0,0,false,false,false,1).unwrap();
        match (action,row[12]) {
            (5,1)=>Err(error),
            _=>unreachable!(),
        }
    }
}
