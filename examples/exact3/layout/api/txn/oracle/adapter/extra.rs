
// Additional private inputs, appended only to disposable crate copies after
// the original suites. Run the very same test against the stock Rust bodies.
#[test]
fn txn_runtime_observations() {
    {
        let mut tree=SimpleTree::default();
        let parent=tree.insert(None,BoxStyle::default());
        let child=tree.insert(Some(parent),BoxStyle::default());
        let mut job=LayoutReleases::default().into_job(
            1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        println!("TXN drained {}",job.drain_turn_releases());
        job.begin_txn();
        job.state.txn.mark_dirty(child);
        let slices=LayoutCheckpoints::default();
        let mut task=job.txn_revalidate_roots(&[],&slices);
        let _=slices.run_to_completion(task.as_mut(),&mut Budget::new(100)).unwrap();
        drop(task);
        println!("TXN escalation {}",job.tree.epoch(parent)==job.tree.turn());
        assert!(job.rollback_txn(&mut Budget::new(8)).is_some());
    }
    {
        // Roll back the first 64 children of an interrupted private tree
        // operation. The public job requires a removal to finish first.
        let mut tree=SimpleTree::default();
        let root=tree.insert(None,BoxStyle::default());
        let children: Vec<_>=(0..65).map(|_|tree.insert(Some(root),BoxStyle::default())).collect();
        let mut original=String::new();
        tree.state_text(&mut original);
        tree.begin_turn();
        let mut removed=tree.remove_one_capturing(root,&mut Vec::new(),true);
        assert_eq!(tree.orphan_children(&mut removed),&children[..64]);
        assert!(!tree.restore_children(&mut removed));
        tree.restore_removed(removed,&mut AncestorUndo::default());
        let mut restored=String::new();
        tree.state_text(&mut restored);
        assert_eq!(restored,original);
    }
    for commit in [false, true] {
        let mut tree=SimpleTree::default();
        let parent=tree.insert(None,BoxStyle::default());
        let first=tree.insert(Some(parent),BoxStyle::default());
        let removed=tree.insert(Some(parent),BoxStyle::default());
        let last=tree.insert(Some(parent),BoxStyle::default());
        let children: Vec<_>=(0..129).map(|_|tree.insert(Some(removed),BoxStyle::default())).collect();
        tree.set_text(first,"original".into());
        tree.set_paragraph_limit(first,core::num::NonZeroU32::new(3));
        tree.set_epoch(first,Epoch(41));
        tree.set_epoch(parent,Epoch(57));
        let old_style=tree.style_epoch(first);
        let prior=tree.epoch(children[0]);
        let mut job=LayoutReleases::default().into_job(
            1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        job.begin_txn();
        job.txn_set_paragraph_limit(first,None);
        job.txn_set_text(first,"replacement".into());
        job.txn_remove_begin(removed);
        for end in [64,128,129] {
            assert_eq!(job.txn_remove_step(),end==129);
            for (i,&child) in children.iter().enumerate() {
                assert_eq!(job.tree.parent(child),(i>=end).then_some(removed));
                assert_eq!(job.tree.epoch(child),if i<end {job.tree.turn()} else {prior});
            }
        }
        if commit {
            while !job.commit_txn(&mut Budget::new(2)) {}
            assert_eq!(job.tree.children(parent),&[first,last]);
            assert_eq!(job.tree.text(first),"replacement");
            assert_eq!(job.tree.paragraph_limit(first),None);
        } else {
            while job.rollback_txn(&mut Budget::new(2)).is_none() {}
            assert_eq!(job.tree.children(parent),&[first,removed,last]);
            assert_eq!(job.tree.epoch(parent),Epoch(57));
            assert_eq!(job.tree.epoch(first),Epoch(41));
            assert_eq!(job.tree.style_epoch(first),old_style);
            assert_eq!(job.tree.text(first),"original");
            assert_eq!(job.tree.paragraph_limit(first).unwrap().get(),3);
            for (i,&child) in children.iter().enumerate() {
                assert_eq!(job.tree.parent(child),Some(removed));
                assert_eq!(job.tree.child_index(child),Some(i));
                assert_eq!(job.tree.epoch(child),prior);
            }
        }
    }
    {
        let mut tree=SimpleTree::default();
        let parent=tree.insert(None,BoxStyle::default());
        let child=tree.insert(Some(parent),BoxStyle::default());
        let mut job=LayoutReleases::default().into_job(
            1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        let id=job.state.arena.insert_in_space(&ConstraintSpace::default(),
            job.tree.deps(child),job.tree.hints(child),job.tree.epoch(child),
            Fragment{node:child,..Default::default()});
        let mut result=RevalidationResult::default();
        result.receive(17,(child,false,LayoutReceipt{base_root:None,new_root:id,ops:Vec::new()}));
        println!("TXN reserve {}",result.receipts.capacity()>=18);
        job.state.patched_live.insert(child,(id,vec![parent;65]));
        job.state.patched_above.insert(parent,65);
        job.begin_txn();
        job.save_patched_for_txn(child);
        let Some(TxnUndo::PatchedLive{old:Some((saved,chain)),..})=job.state.txn.undo.last_mut() else {panic!()};
        assert_eq!((*saved,chain.as_slice()),(id,&[parent;65][..]));
        while !job.commit_txn(&mut Budget::new(10)) {}
        for _ in 0..2 {
            let done=job.uncount_chain(child);
            println!("TXN debit {done} {} {:?}",job.state.patched_live.get(&child).unwrap().1.len(),
                job.state.patched_above.get(&parent));
        }
        job.begin_txn();
        job.txn_remove_begin(child);
        assert!(job.txn_remove_step());
        assert!(job.commit_txn(&mut Budget::new(8)));
        println!("TXN eviction {}",job.state.patched_live.contains_key(&child));
    }
    // Warm the cache in the current turn. Asking the same question must
    // return the same ID, even with a patch below this isolated boundary.
    for inside in [false,true] {
        struct Fixed;
        impl SolverFrame for Fixed {
            fn step(&mut self, ctx:&mut StepContext<'_>, _: &mut Budget) -> FrameStep {
                FrameStep::Finish(FrameAnswer::Layout(ctx.arena.insert(Fragment {
                    node:ctx.node, key:ctx.key.unwrap(), ..Default::default()
                })))
            }
        }
        let mut tree=SimpleTree::default();
        let parent=tree.insert(None,BoxStyle::default());
        let node=tree.insert(Some(parent),BoxStyle::default());
        let leaf=tree.insert(Some(node),BoxStyle::default());
        let mut job=LayoutReleases::default().into_job(
            1,1,tree,SolverRegistry::new(|_,_|Ok(Box::new(Fixed))));
        let slices=LayoutCheckpoints::default();
        let space=ConstraintSpace::default();
        let arena=job.state.arena.clone();
        let root=arena.insert_in_space(&space,job.tree.deps(parent),job.tree.hints(parent),
            job.tree.epoch(parent),Fragment{node:parent,..Default::default()});
        let root_space=arena.intern_space_for(&space,job.tree.deps(parent),job.tree.hints(parent));
        job.state.accepted_roots.insert(parent,(root_space,Solver::Block,root));
        job.state.caches.cache_for(&arena,parent).observed=Some(Box::default());
        job.begin_txn();
        job.ensure_txn_turn();
        job.touch_local_with_undo(node);
        let old={
            let mut counts=RevalidationResult::default();
            let answer={
                let mut warm=core::pin::pin!(job.run_isolated(node,Solver::Block,
                    QuestionKind::Layout(space.clone()),&slices,&mut counts));
                slices.run_to_completion(warm.as_mut(),&mut Budget::new(100)).unwrap()
            };
            println!("TXN warm {} {}",counts.spent,job.state.last_root_run_serial!=0);
            let FrameAnswer::Layout(id)=answer else {unreachable!()};
            id
        };
        let sid=arena.intern_space_for(&space,job.tree.deps(node),job.tree.hints(node));
        let mut obs=super::ObservedNode::default();
        obs.parent=Some(parent);
        obs.parent_epoch=job.tree.epoch(parent);
        obs.questions.push((Solver::Block,super::ObservedAnswer::Layout{space:sid,fragment:old}));
        job.state.caches.cache_for(&arena,node).observed=Some(Box::new(obs));
        if inside {
            let patch=arena.insert_in_space(&space,job.tree.deps(leaf),job.tree.hints(leaf),
                job.tree.epoch(leaf),Fragment{node:leaf,..Default::default()});
            for _ in 0..2 {
                let mut record=core::pin::pin!(job.record_patched_live(leaf,patch,Some(node),&slices));
                slices.run_to_completion(record.as_mut(),&mut Budget::new(100));
            }
            assert_eq!(job.state.patched_live.get(&leaf).unwrap().1,[node,parent]);
            assert_eq!(job.state.patched_above.get(&node).map(|n|n.to_owned()),Some(1));
            arena.release(patch);
        }
        assert_eq!(job.state.patched_above.contains_key(&node),inside);
        job.state.txn.mark_dirty(node);
        let mut task=job.txn_revalidate_roots(&[],&slices);
        let r=slices.run_to_completion(task.as_mut(),&mut Budget::new(100)).unwrap();
        drop(task);
        let accepted=job.state.caches.observation(&node).unwrap().accepted;
        assert_eq!(accepted,Some(old));
        println!("TXN inside {inside} {} {} {} {}",r.nodes_revalidated,r.short_circuits,
            r.receipts.len(),job.state.patched_live.contains_key(&node));
        while job.rollback_txn(&mut Budget::new(8)).is_none() {}
    }
    {
        let mut tree=SimpleTree::default();
        let parent=tree.insert(None,BoxStyle::default());
        let child=tree.insert(Some(parent),BoxStyle::default());
        let job=LayoutReleases::default().into_job(
            1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        let slices=LayoutCheckpoints::default();
        let mut depth=core::pin::pin!(job.depth_of(child,&slices));
        let mut budget=Budget::new(3);
        let level=slices.run_to_completion(depth.as_mut(),&mut budget);
        println!("TXN depth {level} {}",budget.spent);
    }
    {
        let mut tree=SimpleTree::default();
        let parent=tree.insert(None,BoxStyle::default());
        let child=tree.insert(Some(parent),BoxStyle::default());
        let mut job=LayoutReleases::default().into_job(
            1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        job.begin_txn();
        job.txn_set_leaf(child,Some(alloc::rc::Rc::new(LeafMetrics::fixed([Default::default();2]))));
        println!("TXN leaf {} {} {}",job.state.txn.dirty.len(),job.state.txn.undo.len(),job.tree.epoch(parent).0);
        let _=job.rollback_txn(&mut Budget::new(8)).unwrap();
    }
    {
        let mut tree=SimpleTree::default();
        let parent=tree.insert(None,BoxStyle::default());
        for _ in 0..127 {tree.insert(Some(parent),BoxStyle::default());}
        let mut job=LayoutReleases::default().into_job(
            1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        job.begin_txn();
        let child=job.txn_insert(Some(parent),BoxStyle::default());
        let old_epoch=job.tree.epoch(child);
        job.state.txn.undo.push(TxnUndo::Epoch{key:child,old_epoch});
        for _ in 0..3 {
            let poll=job.rollback_txn(&mut Budget::new(1));
            println!("TXN wide {poll:?} {} {}",job.tree.children(parent).len(),job.state.txn.undo.len());
            if poll.is_some() {break;}
        }
    }
    {
        let mut tree=SimpleTree::default();
        let first=tree.insert(None,BoxStyle::default());
        let second=tree.insert(None,BoxStyle::default());
        let child=tree.insert(Some(first),BoxStyle::default());
        let mut job=LayoutReleases::default().into_job(
            1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        job.begin_txn();
        job.restore_epoch_if_live(first,Epoch(73));
        job.restore_epoch_if_live(second,Epoch(81));
        job.restore_root(first,None);
        job.restore_observation(first,None);
        println!("TXN epochs {} {}",job.tree.epoch(first).0,job.tree.epoch(second).0);
        job.txn_reparent(child,second,0);
        let suspended=job.rollback_txn(&mut Budget::new(0));
        println!("TXN suspend {suspended:?} {}",job.state.txn.ancestor_undo.is_some());
        let done=job.rollback_txn(&mut Budget::new(8));
        println!("TXN reattach {done:?} {} {} {}",job.tree.parent(child)==Some(first),
            job.tree.epoch(first).0,job.tree.epoch(second).0);
        job.begin_txn();
        let mut none=Budget::new(0);
        let first_poll=job.commit_txn(&mut none);
        let last_poll=job.commit_txn(&mut Budget::new(1));
        println!("TXN commit {first_poll} {last_poll} {}",job.state.txn.active);
    }
    {
        let mut tree=SimpleTree::default();
        let root=tree.insert(None,BoxStyle::default());
        let mut job=LayoutReleases::default().into_job(
            1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        let id=job.intern_calc_value(CalcExpression {px:9.5,..Default::default()}.into());
        println!("TXN value {} {}",id.0,job.tree.calc.get(id).px.to_bits());
        for fraction in [f64::NEG_INFINITY,f64::INFINITY] {
            for _ in 0..2 {
                let id=job.intern_calc(CalcExpression {px:10.,fraction,..Default::default()});
                let stored=job.tree.calc.get(id);
                println!("TXN infinite {} {} {}",id.0,stored.px.is_nan(),stored.fraction.to_bits());
            }
        }
        job.begin_txn();
        let mut style=BoxStyle::default();
        job.txn_set_style(root,style.clone());
        println!("TXN unchanged {}",job.state.txn.undo.len());
        style.display=Display::Flex;
        job.txn_set_shared_style(root,alloc::rc::Rc::new(style));
        job.txn_set_leaf(root,Some(alloc::rc::Rc::new(LeafMetrics::fixed([Default::default();2]))));
        println!("TXN changed {} {} {} {}",job.state.txn.undo.len(),job.state.txn.dirty.len(),
            job.tree.style(root).display as u32,job.tree.has_measured_leaf(root));
        let n=job.rollback_txn(&mut Budget::new(2)).unwrap();
        println!("TXN restored {n} {} {}",job.tree.style(root).display as u32,job.tree.has_measured_leaf(root));
    }
    {
        let mut tree=SimpleTree::default();
        let root=tree.insert(None,BoxStyle::default());
        let mut job=LayoutReleases::default().into_job(1,1,tree,
            SolverRegistry::new(|_,_|Err(LayoutRefusal::UnlinkedSolver("txn failure"))));
        job.begin_txn();
        let slices=LayoutCheckpoints::default();
        let roots=[(root,ConstraintSpace::default(),Solver::Block)];
        let mut task=job.txn_revalidate_roots(&roots,&slices);
        let result=slices.run_to_completion(task.as_mut(),&mut Budget::new(100));
        drop(task);
        let error=result.unwrap_err();
        println!("TXN review {error:?} {}",job.state.txn.validating);
        while job.rollback_txn(&mut Budget::new(1)).is_none() {}
    }
    let mut tree = SimpleTree::default();
    let root = tree.insert(None, BoxStyle::default());
    let child = tree.insert(Some(root), BoxStyle::default());
    let _other = tree.insert(Some(root), BoxStyle::default());
    let mut job = LayoutReleases::default().into_job(
        1, 1, tree, SolverRegistry::new(|_, _| unreachable!()));
    for px in [0., -0., -0., 0., 9.5, 9.5] {
        let id = job.intern_calc(CalcExpression { px, ..Default::default() });
        println!("TXN calc {} {}", px.to_bits(), id.0);
    }
    for i in 0..1025 {
        job.tree.calc.insert(CalcExpression { px: 100.+f64::from(i), ..Default::default() });
    }
    for px in [1120.,1121.,1124.,1125.] {
        let id=job.intern_calc(CalcExpression { px, ..Default::default() });
        println!("TXN chunk {px} {}",id.0);
    }
    let slices=LayoutCheckpoints::default();
    let mut task=job.txn_revalidate_roots(&[],&slices);
    let mut budget=Budget::new(1);
    let r=slices.run_to_completion(task.as_mut(),&mut budget).unwrap();
    drop(task);
    println!("TXN idle {} {} {}",r.full_roots,r.receipts.len(),budget.spent);
    job.begin_txn();
    let fragment = job.state.arena.insert_in_space(&ConstraintSpace::default(),
        job.tree.deps(root), job.tree.hints(root), job.tree.epoch(root),
        Fragment { node: root, ..Default::default() });
    let arena=job.state.arena.clone();
    job.state.bookmarks.keep(&arena, root, fragment, 7);
    let bad=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        job.txn_reparent(child,root,usize::MAX);
    })).unwrap_err();
    let msg=bad.downcast_ref::<&str>().copied().or_else(|| bad.downcast_ref::<String>().map(String::as_str)).unwrap();
    println!("TXN range refusal {msg}");
    job.txn_reparent(child, root, 1);
    let (lo,hi)=job.state.bookmarks.get(&root).unwrap().dirty_range();
    println!("TXN range {lo} {hi}");
    let added=job.txn_insert(Some(root),BoxStyle::default());
    job.state.bookmarks.keep(&arena,added,fragment,9);
    job.state.bookmarks.overlay(&added,7);
    job.state.txn.undo.push(TxnUndo::PatchedLive {
        key: child, old: Some((fragment, vec![root; 65])),
    });
    for _ in 0..3 {
        let done=job.restore_patched();
        let n=job.state.patched_live.get(&child).unwrap().1.len();
        println!("TXN patch {done} {n}");
    }
    while job.rollback_txn(&mut Budget::new(1)).is_none() {}
    assert!(job.state.bookmarks.get(&added).is_none());
    // A just-mounted child would ordinarily be skipped while its parent
    // is dirty. Name it as a root after a stale prefix. Both admission
    // and solve must see it. Repeat the key with a different solver.
    for prefix in [0,1,255,256,257] {
        struct Fixed;
        impl SolverFrame for Fixed {
            fn step(&mut self, ctx:&mut StepContext<'_>, _: &mut Budget) -> FrameStep {
                FrameStep::Finish(FrameAnswer::Layout(ctx.arena.insert(Fragment {
                    node:ctx.node,key:ctx.key.unwrap(),..Default::default()
                })))
            }
        }
        let mut tree=SimpleTree::default();
        let parent=tree.insert(None,BoxStyle::default());
        let mut registry=SolverRegistry::new(|_,_|Ok(Box::new(Fixed)));
        registry.flex=registry.block;
        let mut job=LayoutReleases::default().into_job(1,1,tree,registry);
        job.begin_txn();
        let child=job.txn_insert(Some(parent),BoxStyle::default());
        let stale=NodeKey{index:child.index,generation:child.generation+1};
        let mut roots=vec![(stale,ConstraintSpace::default(),Solver::Block);prefix];
        roots.push((child,ConstraintSpace::default(),Solver::Block));
        roots.push((child,ConstraintSpace::default(),Solver::Flex));
        let slices=LayoutCheckpoints::default();
        let mut task=job.txn_revalidate_roots(&roots,&slices);
        let r=slices.run_to_completion(task.as_mut(),&mut Budget::new(5000)).unwrap();
        drop(task);
        println!("TXN named {prefix} {} {} {:?}",r.full_roots,r.receipts.len(),
            job.state.accepted_roots.get(&child).map(|(_,solver,_)|solver.to_owned()));
        while job.rollback_txn(&mut Budget::new(8)).is_none() {}
    }
    {
        let mut job=LayoutReleases::default().into_job(1,1,SimpleTree::default(),SolverRegistry::new(|_,_|unreachable!()));
        job.tree.calc.insert(CalcExpression{px:11.,..Default::default()});
        job.begin_txn();
        let px=CalcExpression{px:9.,..Default::default()};
        let half=CalcExpression{fraction:0.5,..Default::default()};
        let scale=CalcValue::binary(CalcOperator::Multiply,half.into(),CalcValue::Number(2.)).unwrap();
        let cmp=CalcValue::compare(CalcFunction::Min,vec![px.into(),scale]).unwrap();
        let id=job.intern_calc_value(cmp);
        let bad=job.tree.calc.insert_length(CalcValue::Number(3.)).unwrap_err();
        for i in 0..65 {job.tree.calc.insert(CalcExpression{px:f64::from(i),..Default::default()});}
        println!("TXN program {} {} {} {} {}",bad,id.0,job.tree.calc.get(id).px.to_bits(),
            job.tree.calc.expressions.len(),job.tree.calc.compare.is_some());
        for _ in 0..10 {
            let result=job.rollback_txn(&mut Budget::new(1));
            println!("TXN suffix {:?} {} {}",result,job.tree.calc.expressions.len(),job.tree.calc.compare.is_some());
            if result.is_some(){break;}
        }
        assert_eq!(job.tree.calc.expressions.len(),1);
    }
    {
        let mut tree=SimpleTree::default();
        let root=tree.insert(None,BoxStyle::default());
        let mut parent=root;
        for _ in 0..129 {parent=tree.insert(Some(parent),BoxStyle::default());}
        let prior=*tree.deps(root);
        let mut job=LayoutReleases::default().into_job(1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        job.begin_txn();
        let mut style=BoxStyle::default();
        style.size[0]=LengthValue::Percent(0.5);
        job.txn_insert(Some(parent),style);
        for _ in 0..10 {
            let result=job.rollback_txn(&mut Budget::new(1));
            println!("TXN ancestors {:?} {} {}",result,job.tree.deps(root).percentage[0],job.state.txn.ancestor_undo.is_some());
            if result.is_some(){break;}
        }
        assert_eq!(prior,*job.tree.deps(root));
    }
    // Leave a future suspended with a live heap and partially filled
    // mark storage, then exercise the normal rollback after cancellation.
    for stop in [0,1,2] {
        let mut tree=SimpleTree::default();
        let keys:Vec<_>=(0..65).map(|_|tree.insert(None,BoxStyle::default())).collect();
        let mut job=LayoutReleases::default().into_job(1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        job.begin_txn();
        for key in keys {job.state.txn.mark_dirty(key);}
        let slices=LayoutCheckpoints::default();
        let mut task=job.txn_revalidate_roots(&[],&slices);
        let mut budget=Budget::new(17);
        for _ in 0..=stop {assert!(slices.poll(task.as_mut(),&mut budget).is_pending());}
        drop(task);
        println!("TXN abandon {stop} {} {} {} {}",budget.remaining,budget.spent,
            job.state.txn.dirty.len(),job.state.txn.scratch_queued.len());
        while job.rollback_txn(&mut Budget::new(8)).is_none() {}
    }
    // Compare a nonempty free chain before the next insertion
    // consumes its head. Both successor links must be walked.
    let mut tree=SimpleTree::default();
    let a=tree.insert(None,BoxStyle::default());
    let b=tree.insert(None,BoxStyle::default());
    tree.remove(b);
    tree.remove(a);
    let mut text=String::new();
    tree.state_text(&mut text);
    println!("TXN {}",text.lines().last().unwrap());
    let reused=tree.insert(None,BoxStyle::default());
    println!("TXN reuse {} {}",reused.index,reused.generation);
}
