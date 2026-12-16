from workspace import method
from scheduler import span

def install(s):
    s=s.replace("assert!(cur.remaining > 0,", "assert!(jobs_k::ffi::la_jobs_resume(cur.remaining).unwrap(),")
    s=s.replace("s.pass_serial.wrapping_add(1).max(1)","jobs_k::ffi::la_jobs_next_serial(s.pass_serial).unwrap()")
    s=s.replace("self.state.pass_serial.wrapping_add(1).max(1)","jobs_k::ffi::la_jobs_next_serial(self.state.pass_serial).unwrap()")
    s=s.replace("(mark.fragment == prev).then(|| mark.dirty_range())","mark.view(node,prev)")
    s=s.replace("Option<&alloc::collections::BTreeSet<usize>>","Option<&[usize]>")
    s=s.replace("(mark.fragment == prev).then_some(&mark.overlays)","mark.view(node,prev).map(|_|mark.overlays.ordered())")
    s=inline(s)
    s=method(s,"can_memo_decline",body="""
        let (intrinsic,x,y)=match kind {
            QuestionKind::Layout(sp)|QuestionKind::Measure(sp)=>(false,sp.available[0]==Available::MinContent,sp.available[1]==Available::MinContent),
            _=>(true,false,false),
        };
        jobs_k::ffi::la_jobs_can_memo(intrinsic,x,y).unwrap()
    """)
    s=method(s,"tx_root_cold_ok",body="""
        jobs_k::ffi::la_jobs_tx_root(work.record_observations,q.solver as u32,
            matches!(input,CacheInput::Box(..)),self.state.patched_live.contains_key(&q.node),
            self.state.bookmarks.get(&q.node).is_some(),self.tree.style(q.node).display.is_grid_lanes()).unwrap()
    """)
    s=span(s,"let record_tx_cold = work.record_observations","let prev_for_node",'''let record_tx_cold=jobs_k::ffi::la_jobs_tx_inline(work.record_observations,
            matches!(input,CacheInput::Box(CacheKind::Layout,..)),budget.remaining,bookmark_matches,
            q.solver==Solver::Grid && self.tree.style(q.node).display.is_grid_lanes(),
            self.state.patched_live.contains_key(&q.node)).unwrap();
        ''')
    s=span(s,"if cs.position == Position::Sticky","                let cache = self.state.caches.cache_for",'''let solver=match jobs_k::ffi::la_jobs_seed_solver(cs.display as u32,cs.position==Position::Sticky,cs.establishes_columns()).unwrap(){
                    0=>Solver::Block,1=>Solver::Flex,2=>Solver::Grid,_=>continue
                };
''')
    s=method(s,"truncate_obs",body="""
        if let Some(s)=self.obs.as_deref_mut() {
            let mut counts=[crate::job::job_count(s.records.len()),crate::job::job_count(s.bookmarks.len())];
            jobs_k::ffi::la_jobs_truncate(&mut counts,crate::job::job_count(mark.0),crate::job::job_count(mark.1)).unwrap();
            s.records.truncate(counts[0] as usize);
            s.bookmarks.truncate(counts[1] as usize);
        }
    """)
    s=s.replace("if rec.child_run.is_some() {","""let action=|after| jobs_k::ffi::la_jobs_drain(rec.child_run.is_some(),rec.intrinsic_sizes.is_some(),rec.measure_unconstrained_block,after).unwrap();
            if action(0)==1 {""")
    s=s.replace("if let Some(sizes) = rec.intrinsic_sizes {","if action(1)==2 {let sizes=rec.intrinsic_sizes.unwrap();")
    s=s.replace("if rec.measure_unconstrained_block {","if action(2)==3 {")
    s=method(s,"patched_fragment",body="""
        let word=|id: Option<FragmentId>| id.map_or(0,|i| (1u64<<32)|u64::from(i.0));
        let live=self.patched_live.and_then(|p|p.get(&node)).map(|v|v.0);
        let accepted=self.caches.and_then(|c|c.observation(&node)).and_then(|o|o.accepted);
        let result=jobs_k::ffi::la_jobs_patch_fragment(word(live),word(accepted)).unwrap();
        (result!=0).then_some(FragmentId(result as u32))
    """)
    s=method(s,"prev_serial",body="""
        let observed=self.caches.and_then(|c|c.observation(&node));
        let serial=observed.map_or(0,|o|o.run_serial);
        jobs_k::ffi::la_jobs_prev_serial(observed.is_some(),serial).unwrap().then_some(serial)
    """)
    s=method(s,"mark_transient_decline",body="self.transient(true);")
    s=method(s,"take_transient_decline",body="self.transient(false)")
    s=method(s,"has_patched",body="""
        jobs_k::ffi::la_jobs_patched(self.any_patched,
            self.patched_live.is_some_and(|p|p.contains_key(&node)),
            self.caches.is_some_and(|c|c.observation(&node).is_some_and(|o|o.has_patched_descendant))).unwrap()
    """)
    s=method(s,"has_builtin_leaf",body="""
        jobs_k::ffi::la_jobs_builtin_leaf(!self.registry.is_default(),self.registry.has_leaf_factory()).unwrap()
    """)
    for start,end,states in [
        ("pub fn has_builtin(&mut self", "        self.probe_builtin(solver, slot)","self.builtin"),
        ("pub(crate) fn has_builtin_solver(", "        let mut dummy =", "&work.builtin_solvers")
    ]:
        pos=s.index(start)
        s=s[:pos]+span(s[pos:],"        if !self.registry.is_default()",end,"""
        match jobs_k::ffi::la_jobs_builtin(STATES,solver as u32,!self.registry.is_default()).unwrap(){
            1=>return false,
            2=>return true,
            _=>{}
        }
""".replace("STATES",states))
    s=s.replace("self.probe_builtin(solver, slot)","self.probe_builtin(solver,Work::pool_slot(solver).unwrap())")
    probe="jobs_k::ffi::la_jobs_probe(solver as u32,ok,false,self.builtin).unwrap()"
    for tail in ("\n            return ok;","\n        ok"):
        before="self.builtin[slot] = if ok { 2 } else { 1 };"+tail
        assert s.count(before)==1
        s=s.replace(before,"return "+probe+";" if "return" in tail else probe)
    s=s.replace("self.pool[slot].len() < MAX_POOLED_FRAMES", "jobs_k::ffi::la_jobs_can_pool(solver as u32,u32::try_from(self.pool[slot].len()).unwrap()).unwrap()")
    s=span(s,"        if ctx.provisional.is_some()", "        let saved_prev", """
        let mut a=0;
        let mut reply=ctx.provisional.is_some();
        let mut frame=None;
        loop {
            a=jobs_k::ffi::la_jobs_attempt(a,reply).unwrap();
            reply=match a {
                0=>return None,
                1=>self.has_builtin(solver),
                2=>self.cold_declined.contains(&ctx.node),
                3=>{frame=self.pool[Work::pool_slot(solver)?].pop();frame.is_some()},
                4=>{frame=self.registry.frame_non_leaf(&Question{solver,node:ctx.node,kind:kind.clone()}).ok();frame.is_some()},
                5=>frame.as_ref().unwrap().allows_cold_inline_dispatch(),
                6=>frame.as_mut().unwrap().prepare_for_pool(),
                7=>break,
                _=>unreachable!()
            };
        }
        let slot=Work::pool_slot(solver)?;
        let frame=frame.unwrap();
""")
    s=s.replace("if res.is_none() && !transient && can_memo_decline(kind) {",
        "if jobs_k::ffi::la_jobs_complete(matches!(res,Some(Ok(_))),matches!(res,Some(Err(_))),transient,can_memo_decline(kind)).unwrap() {")
    s=span(s,"        let allow_cold =\n            (!work.record_observations","        let ctx = StepContext", """        let allow_cold=jobs_k::ffi::la_jobs_inline_allowed(work.record_observations,record_tx_cold,work.cold_declined.contains(&q.node)).unwrap();
""")
    s=span(s,"                if !self.tree.contains(cnode)", "                let cs = self.tree.style(cnode);", """
                let present=self.tree.contains(cnode);
                let same=present && !cprov.is_some() && cspace!=SpaceId::default() && self.tree.epoch(cnode)==cepoch;
                match jobs_k::ffi::la_jobs_dirty(present,cprov.is_some(),cspace!=SpaceId::default(),same,has_children,seed_caches,u32::try_from(dirty_prev.len()).unwrap()).unwrap(){
                    0=>continue,
                    1=>{dirty_prev.push((cnode,cid));stack.push(cid);continue},
                    2=>{stack.push(cid);continue},
                    3=>{},
                    _=>unreachable!()
                }
""")
    s=span(s,"        if !self.registry.is_default() || budget.remaining <= 1", "            w.stack.push(top);", """
        if !jobs_k::ffi::la_jobs_root_ready(self.registry.is_default(),budget.remaining).unwrap(){return None;}
        let top=w.stack.pop()?;
        let mode=jobs_k::ffi::la_jobs_root_mode(w.record_observations,top.solver_id as u32,
            matches!(top.input,CacheInput::Box(..)),matches!(top.input,CacheInput::Box(CacheKind::Layout,..)),
            self.state.patched_live.contains_key(&top.node),top.provisional.is_some()).unwrap();
        let is_tx_grid_box=mode>=2;
        let record_tx_cold=mode==3;
        if mode==0 || !top.solver.allows_cold_inline_dispatch() {
""")
    s=s.replace("let prev_root = if is_tx_grid_box {","let prev=jobs_k::ffi::la_jobs_root_prev(mode,self.state.txn.active,self.state.any_patched_descendant).unwrap(); let prev_root = if prev==2 {")
    s=s.replace("} else if !self.state.txn.active && !self.state.any_patched_descendant {","} else if prev==1 {")
    s=s.replace("s == prev_space && e != prev_epoch","jobs_k::ffi::la_jobs_warm(mode,s==prev_space,e==prev_epoch).unwrap()")
    # The reused-frame and newly acquired-frame branches both consult
    # the same completion rule as nested cold attempts.
    guard="None if !transient && can_memo_decline(&q.kind)"
    assert s.count(guard)==2
    s=s.replace(guard,"None if jobs_k::ffi::la_jobs_complete(false,false,transient,can_memo_decline(&q.kind)).unwrap()")
    s=s.replace("if budget.remaining > 1 {\n                    w.cold_declined.insert(top.node);",
                "if jobs_k::ffi::la_jobs_root_ready(true,budget.remaining).unwrap() {\n                    w.cold_declined.insert(top.node);")
    return sink(s)

def views(src):
    from pathlib import Path
    path=src/"incremental/children.rs"
    s=path.read_text().replace("use alloc::collections::BTreeSet;", "")
    s=s.replace("pub overlays: BTreeSet<usize>", "pub overlays: OverlayIndex")
    s=s.replace("overlays: BTreeSet::new()", "overlays: OverlayIndex::default()")
    s=method(s,"changed",body="""
        let mut row=self.row();
        jobs_k::ffi::la_jobs_changed(&mut row,first as u64,end as u64).unwrap();
        (self.first,self.end)=(row[2] as usize,row[3] as usize);
    """)
    path.write_text(s+"\n"+Path(__file__).with_name("overlay.rs").read_text())


def inline(s):
    from pathlib import Path
    first="let inline_res = frame.try_answer_inline(&q.kind, &ctx, budget).or_else(|| {"
    assert s.count(first)==2 and s.count("if !allow_cold {")==2
    s=s.replace("let allow_cold = allow_cold && frame.allows_cold_inline_dispatch();",
                "let opt=allow_cold && frame.allows_cold_inline_dispatch(); let permitted=allow_cold; let allow_cold=opt;")
    s=s.replace(first,"""let before=budget.remaining;
        let offer=frame.try_answer_inline(&q.kind,&ctx,budget);
        let action=inline_action(1,&q.kind,before,budget.remaining,&offer,permitted,opt);
        let inline_res=offer.or_else(|| {""").replace("if !allow_cold {","if action!=2 {")
    for op,kind in [("frame.try_answer_cold_inline(kind, ctx, self, budget);","kind"),
                    ("frame.try_answer_cold_inline(&q.kind, &ctx, &mut cold, budget);","&q.kind"),
                    ("top\n            .solver\n            .try_answer_cold_inline(&kind, &ctx, &mut cold, budget);","&kind")]:
        old="let res = "+op
        assert old in s
        s=s.replace(old,"let before=budget.remaining; "+old+f"\n        assert_eq!(inline_action(2,{kind},before,budget.remaining,&res,true,true),1);")
    return s+"\n"+Path(__file__).with_name("inline.rs").read_text()


def sink(s):
    from pathlib import Path
    s=s.replace("pub(crate) records: Vec<ColdObs>", "pub(crate) records: Vec<[u64;8]>")
    s=s.replace("pub(crate) bookmarks: Vec<(NodeKey, FragmentId, u64)>", "pub(crate) bookmarks: Vec<[u64;3]>")
    for name,body in (("reset","self.update(1,pass_serial);"),("clear","self.update(0,0);"),
                      ("take_counts","self.update(2,0)")):
        s=method(s,name,start=s.index("impl ColdObsSink"),body=body)
    s=s.replace("s.records.push(obs);","s.stage(obs);")
    s=method(s,"record_bookmark",body="""
        if let Some(s)=self.obs.as_deref_mut(){s.mark(node,fragment,serial);}
    """)
    s=s.replace("for rec in records.drain(..) {","for row in records.drain(..) {let rec=cold_observation(row);")
    s=s.replace("for (bnode, bfrag, bserial) in bookmarks.drain(..) {",
                "for [node,frag,bserial] in bookmarks.drain(..) {let (bnode,bfrag)=(cold_node(node), FragmentId(frag as u32));")
    s=s.replace("pub struct ColdContext<'a> {","pub struct ColdContext<'a> {\n    scope_ids: [u64;2],")
    s=s.replace("            transient_decline: false,", "            scope_ids:[0;2],\n            transient_decline: false,")
    s=s.replace("let saved_prev = core::mem::replace(&mut self.prev, prev);",
                "let mut checkpoint=[0;6];self.scope(&mut checkpoint,true,false,prev);")
    s=s.replace("let obs_mark = self.obs_mark();","")
    s=s.replace("let saved_transient = core::mem::replace(&mut self.transient_decline, false);","")
    s=s.replace("let transient = core::mem::replace(&mut self.transient_decline, saved_transient);","")
    s=span(s,"        self.prev = saved_prev;", "        if jobs_k::ffi::la_jobs_complete(",
           "        self.scope(&mut checkpoint,false,matches!(res,Some(Ok(_))),None);let transient=checkpoint[5]!=0;\n")
    return s+"\n"+Path(__file__).with_name("sink.rs").read_text()
