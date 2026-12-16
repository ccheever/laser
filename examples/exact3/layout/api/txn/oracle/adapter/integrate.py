import os, subprocess, re, sys
from pathlib import Path
from run import RUST, run
from workspace import mirror, method

folder=Path(__file__).resolve().parent
out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"txn"

def span(s,left,right,body):
    i=s.index(left)
    return s[:i]+body+s[s.index(right,i):]

def producers(src):
    # Reuse the producer adapters in the same disposable workspace.
    api=folder.parents[2]
    jobs=api/"jobs/oracle/adapter"
    sys.path.insert(0,str(jobs))
    from scheduler import install
    import cold, shape
    # Use the producers' public overlay recipe in this same workspace.
    retire=src/"retirement.rs"
    old=retire.read_text()
    docs=old[old.index("    /// The owner"):old.index("    pub fn job(")]
    retire.write_text((jobs/"retire.rs").read_text().replace("    pub fn job(",docs+"    pub fn job("))
    job=src/"job.rs"
    code=install(job.read_text())
    code=span(code,"        let withheld = budget.remaining.saturating_sub(1);","        self.0.set(*budget);","""
        let offer=txn_k::la_txn_window(0,budget.remaining,budget.spent,0).unwrap();
        assert_ne!(offer,u64::MAX);
        budget.remaining=offer as u32;
        let withheld=(offer>>32) as u32;
""")
    code=code.replace("budget.remaining += withheld;","budget.remaining=txn_k::la_txn_window(2,budget.remaining,budget.spent,withheld).unwrap().try_into().unwrap();")
    code=code.replace("writes: VecDeque<Write<T>>","writes: JobWrites<T>").replace("writes: VecDeque::new()","writes: JobWrites::new(session,generation)")
    code=code.replace("use crate::no_std_collections::HashMap;","").replace("collections::{BTreeMap, LinkedList, VecDeque}","collections::LinkedList")
    code=code.replace("BTreeMap<ShapeTicket, (usize, ShapeInput)>","Vec<usize>")
    start=code.index("if self.tree.mutations().is_none()",code.index("pub fn write("))
    end=code.index("self.writes.push_back(Box::new(edit));",start)+len("self.writes.push_back(Box::new(edit));")
    code=code[:start]+"""if !self.writes.enqueue(self.tree.mutations().is_some(),Box::new(edit)) {
            return WriteDisposition::ReadOnly;
        }"""+code[end:]
    code=code.replace("generation,\n            ..Default::default()", "generation,\n            inline_cache: InlineCacheSlot::owned(session,generation),\n            ..Default::default()")
    lines=src/"lines.rs"
    lines.write_text(span(lines.read_text(),"#[derive(Default)]\npub struct InlineCacheSlot","#[cfg(test)]",(jobs/"cache_slot.rs").read_text()))
    code=code.replace("stack: Vec<ActiveFrame>","stack: FrameStack")
    code=code.replace("pub trait SolverFrame {","pub trait SolverFrame { fn jobs_provider(&self)->&'static str {core::any::type_name::<Self>()}")
    code+="\n"+(jobs/"providers.rs").read_text()
    cold.views(src)
    job.write_text(code+"\n"+(jobs/"writes.rs").read_text()+"\n"+(jobs/"stack.rs").read_text())
    cold_path=src/"job/cold.rs"
    cold_path.write_text(cold.install(cold_path.read_text()).replace("        self.0.set(*budget);","""
        let offer=txn_k::la_txn_window(1,budget.remaining,budget.spent,0).unwrap();
        assert_ne!(offer,u64::MAX);
        budget.remaining=offer as u32;
        self.0.set(*budget);""",1))
    shape.install(src)
    for path in (job,retire,cold_path,lines,src/"shaper.rs",src/"job/shaping.rs",src/"incremental/state.rs",src/"incremental/children.rs"):
        path.write_text(path.read_text().replace("jobs_k::","txn_k::"))
    obs=api/"observe/oracle/adapter"
    base=src/"incremental"
    body="\n".join((obs/name).read_text() for name in ["row.rs","observe.rs","summary.rs"])
    (base/"obs_wire.rs").write_text(body.replace("observe_k::","txn_k::"))
    path=base/"observe.rs"
    s=path.read_text()
    for i,name in enumerate(["clone_retaining","end_run","clear_questions","release_all","retain","release"]):
        assign="*self=" if 0<i<4 else ""
        call="life" if i<4 else "edge"
        s=method(s,name,body=f"{assign}super::obs_wire::{call}(self,arena,{i})")
    s=method(s,"record_observation_inner",
             body="super::obs_wire::record(self,caller,node,solver,kind,answer,node_run,force_ineligible)")
    s=method(s,"parent_summary_eq",body="""use super::obs_wire::*;
        txn_k::la_parent_summary_eq(&summary_style(style),&summary(a),&summary(b)).unwrap()""")
    path.write_text(s)

def overlay(with_styles=False):
    work=mirror("txn_styles" if with_styles else "txn_overlay")
    src=work/"layout/api/src"
    if with_styles:
        # The lengths and admission overlay changed disjoint modules.
        # Use the same generated K binding for all of them.
        style=out/"style/adapter/layout/api/src"
        for name in ("lib.rs","lengths_bridge.rs","percentage.rs","positioned.rs",
                     "calculation.rs","style_forms.rs","style/resolve.rs","style/admission.rs"):
            body=(style/name).read_text()
            (src/name).write_text(body.replace("lengths_k::","txn_k::"))
    import pages
    producers(src)
    pages.install(src)
    import nodes
    nodes.install(src)
    import calcs
    calcs.install(src)
    examples=src.parent/"examples"
    (examples/"common/mod.rs").write_text((folder/"common.rs").read_text())
    # Link only the typed producer handlers each binary can request.
    for tag,name in enumerate(("no_leaf","seeded_leaf_storage","with_leaf")):
        body=(folder/"main.rs").read_text().replace("PRODUCT",str(tag))
        for expected,kind in [(1,"seed"),(2,"measured")]:
            if tag!=expected:
                body=re.sub(rf"(?s)// begin {kind}.*?// end {kind}", "", body)
        (examples/(name+".rs")).write_text(body)
    path=src/"incremental.rs"
    s=path.read_text().replace("use alloc::collections::BinaryHeap;",(folder/"heap.rs").read_text())
    s=s.replace("BinaryHeap<(usize, NodeKey)>","KHeap").replace("BinaryHeap::new()","KHeap::default()")
    s=method(s,"inserted",body="txn_k::la_txn_inserted(key.index,self.initial_slots.try_into().unwrap(),self.recycled.contains(&key)).unwrap()")
    s=span(s,"        if change != crate::style::StyleChangeKind::SelfOnly", "        for anc in crossed", """
        let p=self.tree.parent(key);
        let pos=self.tree.style(key).position;
        let bits=txn_k::la_txn_style_targets(change as u32,p.is_some(),
            matches!(pos, Position::Absolute|Position::Fixed),placed_by.is_some() && placed_by!=p).unwrap();
        if change!=crate::style::StyleChangeKind::SelfOnly { self.child_changed(key); }
        if bits&1!=0 { self.state.txn.mark_dirty(key); }
        if bits&2!=0 { self.state.txn.mark_dirty(p.unwrap()); }
        if bits&4!=0 { self.state.txn.mark_dirty(placed_by.unwrap()); }
""")
    s=span(s,"        if self.state.bookmarks.get(&node).is_some()","            self.ask(&mut work", """
        if txn_k::la_txn_ask_immediate(self.state.bookmarks.get(&node).is_some(),
            self.tree.style(node).display.is_grid_lanes()).unwrap() {
""")
    s=span(s,"        while budget.remaining > 0", "                let mut w = self.state.current.take().unwrap();", """
        loop {
            let action=match self.state.current.as_mut() {
                Some(w)=>txn_k::la_txn_next_frame(budget.remaining,true,w.pending_ask.is_some(),
                    w.stack.is_empty(),w.resuming.get_mut().is_some()),
                None=>txn_k::la_txn_next_frame(budget.remaining,false,false,false,false),
            }.unwrap();
            if action==0 {break;}
            if action==5 {return Err(LayoutRefusal::UnsupportedSpace);}
            if action==1 {
""")
    s=s.replace("\n            if w.stack.is_empty() {","\n            if action==2 {",1)
    s=s.replace("if w.resuming.get_mut().is_some() {","if action==3 {")
    s=s.replace("match (answer, frame.input) {", """
                    let flags=txn_k::la_txn_finish_frame(
                        matches!(answer,FrameAnswer::Layout(_)),
                        matches!(frame.input,CacheInput::Box(..)),provisional.is_some(),
                        w.stack.is_empty(),self.registry.is_default()).unwrap();
                    if flags==0 {panic!("solver answered a different question");}
                    match (answer, frame.input) {""")
    s=s.replace("let id = if provisional.is_none() {","let id = if flags&4==0 {")
    s=s.replace("if w.stack.is_empty() {\n                                self.state.last_root_run_serial", "if flags&8!=0 {\n                                self.state.last_root_run_serial")
    s=s.replace("if provisional.is_none() {\n                                cache.store_intrinsic", "if flags&16!=0 {\n                                cache.store_intrinsic")
    s=s.replace("if !w.stack.is_empty() {","if flags&32!=0 {")
    assert s.count("la_txn_finish_frame")==1 and "if action==2" in s
    from control import controls, frame_events
    s=frame_events(controls(s,src))
    for field in ("scratch_queued","scratch_solved"):
        s=s.replace(field+": NodeMarks",field+": revalidate::TxnMarks")
        s=s.replace("            &mut self."+field+",\n","")
    path.write_text(s+"\nmod obs_wire;\n")
    path=src/"incremental/revalidate.rs"
    s=path.read_text()
    s=method(s,"validate",body="self.txn_review(roots,slices).await")
    s=s.replace("self.state.txn.validating = true;", """let entry=txn_k::la_txn_review_status(self.state.txn.active,false).unwrap();
            self.state.txn.validating = entry!=0;""")
    s=s.replace("self.state.txn.validating = false;", "self.state.txn.validating=txn_k::la_txn_review_status(self.state.txn.active,true).unwrap()==1;")
    s=s[:s.index("struct HeldMarks {")]+(folder/"held.rs").read_text()
    path.write_text(s+"\n"+(folder/"review.rs").read_text())
    path=src/"incremental/rollback.rs"
    s=path.read_text()
    tests=s[s.index("#[cfg(test)]"):]
    s=span(s,"        while budget.charge(1)", "    fn finish_end", """
        self.txn_effects(budget,true,&mut AncestorUndo::default())
    }

""")
    s=span(s,"        while budget.charge(1)", "        self.state.txn.ancestor_undo =", """
        if self.txn_effects(budget,false,walk) {return Some(replayed);}
""")
    s=method(s,"undo_record",body="self.txn_restore(item,walk)")
    s=method(s,"restore_patched",body="self.txn_patch()")
    s=method(s,"wide_order_undo",body="Self::txn_order(tree,item)")
    s=s.replace("if !self.state.txn.active {", "if txn_k::la_txn_end_enter(self.state.txn.active,true,false).unwrap()==0 {",1)
    s=span(s,"        if !self.state.txn.active {","        let mut suspended =", """
        let prior=match self.state.txn.ending {Some(TxnEnd::Rollback(n))=>Some(n),_=>None};
        let replayed=match txn_k::la_txn_end_enter(self.state.txn.active,false,prior.is_some()).unwrap() {
            0=>return Some(0),
            3=>prior.unwrap(),
            2=>{
                self.cancel();
                self.state.txn.retired.clear();
                self.retire_isolated();
                let n=self.state.txn.undo.len();
                self.state.txn.ending=Some(TxnEnd::Rollback(n));
                n
            }
            _=>unreachable!()
        };
""")
    s=method(s,"restore_epoch_if_live",body="""
        let mut value=[0];
        if txn_k::la_txn_restore_epoch(self.tree.contains(key),epoch.0,&mut value).unwrap() {
            self.tree.set_epoch(key,Epoch(value[0]));
        }
""")
    s=span(s,"        self.state.txn.ancestor_undo =", "        None\n    }", """
        self.state.txn.ancestor_undo=match txn_k::la_txn_suspend(suspended.is_some(),local.pending()).unwrap() {
            0=>None,1=>suspended,2=>Some(Box::new(local)),_=>unreachable!()
        };
""")
    s=method(s,"drain_turn_releases",body="""
        let mut op=0;
        let mut pending=false;
        loop {
            let request=txn_k::la_txn_close_request(op,pending,self.tree.removed.is_some()).unwrap();
            op=request as u32;
            match op {
                1=>self.state.txn.reclaim_marks(&self.state.arena),
                2=>pending=self.drain_releases((request>>32) as usize)!=0,
                3=>self.tree.removed.as_mut().unwrap().clear(),
                4=>return true,
                5=>return false,
                _=>unreachable!()
            }
        }
""")
    s=method(s,"finish_end",body="self.clear_txn();")
    s=method(s,"restore_observation",body="""
        let current=match txn_k::la_txn_replace(old.is_some(),false).unwrap() {
            1=>self.state.caches.cache_for(&self.state.arena,key).observed.replace(old.unwrap()),
            2=>self.state.caches.take_observation(&key),
            _=>unreachable!()
        };
        if txn_k::la_txn_replace(false,current.is_some()).unwrap()&4!=0 {
            current.unwrap().release_all(&self.state.arena);
        }
""")
    s=method(s,"restore_root",body="""
        let current=match txn_k::la_txn_replace(old.is_some(),false).unwrap() {
            1=>self.state.accepted_roots.insert(key,old.unwrap()),
            2=>self.state.accepted_roots.remove(&key),
            _=>unreachable!()
        };
        if txn_k::la_txn_replace(false,current.is_some()).unwrap()&4!=0 {
            let (space,_,id)=current.unwrap();
            self.state.arena.release_space(space);
            self.state.arena.release(id);
        }
""")
    assert s.endswith(tests)
    path.write_text(s[:-len(tests)]+(folder/"end.rs").read_text()+"\n"+(folder/"undo.rs").read_text()+"\n"+tests)
    for f in (RUST/"layout/api/tests").rglob("*rs"):
        assert f.read_bytes()==(work/f.relative_to(RUST)).read_bytes()
    return work

def binding(traced=False):
    lib=(out/"traced" if traced else out)/"libtxn_k.rlib"
    lib.parent.mkdir(exist_ok=True)
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=txn_k","-Copt-level=3",
        out/("traced.rs" if traced else "txn.rs"),f"-Lnative={out}","-lstatic=txn","-o",lib,cwd=RUST)
    return f"-Ldependency={lib.parent} --extern=txn_k={lib}"

def integrate(with_styles=False):
    work=overlay(with_styles)
    target=out/("adapted_styles" if with_styles else "adapted")
    if with_styles:
        import runtime
        runtime.instrument(work)
    flags=binding(with_styles)
    env={**os.environ,"RUSTFLAGS":flags,"RUSTDOCFLAGS":flags,"CARGO_TARGET_DIR":str(target)}
    env.pop("CCC_OVERRIDE_OPTIONS",None)
    if with_styles: env["TXN_TRACE"]=str(runtime.trace)
    from profiles import settings
    suites=[]
    for pkg in ("exact-layout","exact-layout-grid"):
        cmd=["cargo","test","--offline","--locked","-p",pkg,"--","--include-ignored"]
        log=out/(("styles-" if with_styles else "")+pkg+".log")
        with log.open("w") as f:
            p=subprocess.run(cmd,cwd=work,env=settings(env,True),stdout=f,stderr=subprocess.STDOUT)
        data=log.read_text()
        counts=re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored",data)
        result=dict(command=" ".join(cmd),exit=p.returncode,
                    passed=sum(int(c[0]) for c in counts),failed=sum(int(c[1]) for c in counts),
                    ignored=sum(int(c[2]) for c in counts))
        if p.returncode:
            print(data[-2800:])
            result["failure"]=data[-1400:].replace(str(work),"$MIRROR").replace(str(out),"$OUT")
        print(result["command"],result["passed"],"passed",flush=True)
        suites.append(result)
    from products import compare
    import json
    cmd=["cargo","build","--offline","--locked","--release","-p","exact-layout","--examples","--message-format=json"]
    artifacts=run(*cmd,cwd=work,env=settings(env,False),capture=True)
    bins={r["target"]["name"]:r["executable"] for r in map(json.loads,artifacts.splitlines()) if r.get("executable")}
    compared=compare(bins,env=env)
    products=dict(command=" ".join(cmd),paired_outputs=compared)
    if with_styles: products["private_vectors"]=runtime.extra(work,env)
    return suites,products
