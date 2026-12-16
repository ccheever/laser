"""Wire the K journal to the producer-owned fields of the pinned job."""
from workspace import method
from pathlib import Path

def change(text,left,right,body):
    i=text.index(left)
    return text[:i]+body+text[text.index(right,i):]

def controls(s,src):
    with (src/"percentage.rs").open("a") as f:
        f.write("""
impl AuthoredPercentage {
    pub(crate) fn txn_bits(self)->[u32;3] { [self.coeff_lo,self.coeff_hi,self.exponent as u32] }
}
""")
    with (src/"incremental/children.rs").open("a") as f:
        f.write("""
impl OverlayIndex {fn is_empty(&self)->bool {self.count==0}}
impl Bookmarks {
    pub(super) fn txn_unmark(&mut self,arena:&FragmentArena,node:&NodeKey) {
        let Some(mark)=self.get(node) else {return;};
        let action=txn_k::la_txn_unmark((u64::from(node.generation)<<32)|u64::from(node.index),
            mark.fragment.0,mark.serial,mark.first as u64,mark.end as u64,!mark.overlays.is_empty()).unwrap();
        assert!(matches!(action,1|2));
        let old=self.0.as_mut().unwrap().remove(node).unwrap();
        if action==2 {arena.retire_values(old.overlays);} else {assert!(old.overlays.is_empty());}
    }
}
impl Bookmark {
    pub(super) fn txn_changed(&mut self,node:NodeKey,first:usize,end:usize) {
        let mut bounds=[self.first as u64,self.end as u64];
        assert!(txn_k::la_txn_dirty_mark((u64::from(node.generation)<<32)|u64::from(node.index),
            self.fragment.0,self.serial,u32::from(!self.overlays.is_empty()),
            first as u64,end as u64,&mut bounds).unwrap());
        (self.first,self.end)=(bounds[0] as usize,bounds[1] as usize);
    }
}
""")
    assert s.count("(*f, chain.clone())")==1
    s=s.replace("(*f, chain.clone())","""
            let pack=|k:&NodeKey|(u64::from(k.generation)<<32)|u64::from(k.index);
            let words:Vec<_>=chain.iter().map(pack).collect();
            let mut saved=vec![0;words.len()];
            if !txn_k::la_txn_save_chain(pack(&key),f.0,&words,&mut saved).unwrap() {
                self.state.arena.release(*f);
                panic!("patch snapshot refused");
            }
            (*f,saved.into_iter().map(|v| NodeKey{generation:(v>>32) as u32,index:v as u32}).collect())""")
    s=method(s,"intern_calc",body="""
        finished!(self, "intern_calc", "turn", "batch of writes", "layout");
        fn row(e:&CalcExpression)->[u32;7] {
            let (x,y)=(e.px.to_bits(),e.fraction.to_bits());
            let [l,h,p]=e.percent.txn_bits();
            [x as u32,(x>>32) as u32,y as u32,(y>>32) as u32,l,h,p]
        }
        let table=&self.tree.calc.expressions;
        // A seven-word row may straddle the ABI length limit before the
        // table itself exhausts CalcId. Keep absolute indices in usize.
        for (chunk,part) in table.chunks(1024).enumerate() {
            let rows:Vec<_>=part.iter().flat_map(row).collect();
            let id=txn_k::la_txn_find_calc(&rows,&row(&expr),part.len().try_into().unwrap()).unwrap();
            assert_ne!(id,u32::MAX,"invalid calculation loan");
            if (id as usize)<part.len() {
                return CalcId((chunk*1024+id as usize).try_into().expect("calc table exhausted"));
            }
        }
        let id=CalcId(table.len().try_into().expect("calc table exhausted"));
        let px=f64::from_bits(txn_k::la_txn_calc_px(expr.px.to_bits(),expr.fraction.to_bits()).unwrap());
        self.tree.calc.expressions.push(CalcExpression {px,..expr});
        id
""")
    s=change(s,"        if let Some((old_f, _)) = self.state.patched_live.get_mut(&node)", "        let mut walked = 0;", """
        let old=self.state.patched_live.get_mut(&node);
        let answer=txn_k::la_txn_post_patch((u64::from(node.generation)<<32)|u64::from(node.index),
            old.is_some(),old.as_ref().map_or(0,|entry|entry.0.0),frag.0).unwrap();
        match answer as u32 {
            1=>{self.state.patched_live.insert(node,(frag,Vec::new()));}
            2=>{
                old.unwrap().0=frag;
                self.state.arena.release(FragmentId((answer>>32) as u32));
                return;
            }
            _=>panic!("patch publication refused")
        }
""")
    s=method(s,"uncount_chain",body="""
        let state=&mut self.state;
        let Some((fragment,chain))=state.patched_live.get_mut(&key) else {return true;};
        let batch=txn_k::la_txn_chain_batch(chain.len() as u64).unwrap();
        let start=chain.len()-(batch as u32 as usize);
        let moved=state.patched_above.txn_links(key,*fragment,false,&chain[start..]);
        chain.truncate(chain.len()-moved);
        batch>>32!=0
""")
    s=method(s,"receive",body="""
        let reserve=txn_k::la_txn_receipt_reserve(self.receipts.len().try_into().unwrap(),
            self.receipts.capacity().try_into().unwrap(),queued.try_into().unwrap()).unwrap();
        if reserve!=0 {self.receipts.reserve_exact(reserve.try_into().unwrap());}
        self.receipts.push(receipt);
""")
    s=method(s,"release",start=s.index("impl TxnUndo"),body="""
        let (tag,observed,root,frag)=match self {
            TxnUndo::Observed{old,..}=>(6,old,None,None),
            TxnUndo::Remove{removed,observed,accepted_root}=>{
                removed.txn_discard();
                (5,observed,accepted_root,None)
            }
            TxnUndo::Fields{snapshot,..}=>{
                snapshot.txn_discard();
                (2,None,None,None)
            }
            TxnUndo::AcceptedRoot{old,..}=>(8,None,old,None),
            TxnUndo::PatchedLive{old,..}=>(9,None,None,old.map(|x|x.0)),
            TxnUndo::AcceptedLegacy(id)=>(11,None,None,id),
            _=>(0,None,None,None)
        };
        let ops=txn_k::la_txn_release_record(tag,observed.is_some(),root.is_some()||frag.is_some()).unwrap();
        if ops&1!=0 {observed.unwrap().release_all(arena);}
        if ops&2!=0 {arena.release_space(root.unwrap().0);}
        if ops&4!=0 {arena.release(frag.or_else(||root.map(|x|x.2)).unwrap());}
""")
    # The local generic stack has a Rust payload per slot. K chooses
    # growth, the active chunk, and directory retention.
    i=s.index("impl<T> Chunked<T>")
    j=s.index("#[derive(Default)]",i)
    chunk=s[i:j].replace("if self.top.len() == CHUNK {","if self.chunk_action(0)==3 {")
    chunk=method(chunk,"pop",body="""
        match self.chunk_action(1) {
            0=>return None,
            2=>self.top=self.full.pop().unwrap(),
            _=>{}
        }
        self.top.pop()
""")
    chunk=method(chunk,"last_mut",body="""
        match self.chunk_action(1) {
            1=>self.top.last_mut(),
            2=>self.full.last_mut()?.last_mut(),
            _=>None
        }
""")
    chunk=method(chunk,"len",body="txn_k::la_txn_chunk_length(self.top.len().try_into().unwrap(),self.full.len().try_into().unwrap()).unwrap().try_into().unwrap()")
    chunk=method(chunk,"is_empty",body="self.chunk_action(1)==0")
    chunk=chunk.replace("if self.full.capacity() > CHUNK {","if self.chunk_action(2)==4 {")
    s=s[:i]+chunk+"""
impl<T> Chunked<T> {
    fn chunk_action(&self,op:u32)->u32 {
        txn_k::la_txn_chunk(op,self.top.len().try_into().unwrap(),self.full.len().try_into().unwrap(),
            self.full.capacity().try_into().unwrap()).unwrap()
    }
}
"""+s[j:]
    s=s.replace("if !self.state.txn.turn_begun || self.state.txn.flushed_since_turn {",
                "if txn_k::la_txn_turn_needed(self.state.txn.turn_begun,self.state.txn.flushed_since_turn).unwrap() {")
    s=method(s,"touch_local_with_undo",body="""
        let old_epoch=self.tree.epoch(key);
        let ops=txn_k::la_txn_touch_effect(old_epoch.0,self.tree.turn().0,self.state.txn.active).unwrap();
        if ops&2!=0 {self.state.txn.undo.push(TxnUndo::Epoch{key,old_epoch});}
        if ops&1!=0 {self.tree.touch_local(key);}
""")
    s=s.replace("if !self.state.txn.active || self.state.txn.inserted(key) {",
        "if txn_k::la_txn_capture(2,self.state.txn.active,self.state.txn.inserted(key),false,true).unwrap()==0 {")
    for name,tag,marks in [("save_observed_for_txn",6,"observed_saved"),("save_accepted_root_for_txn",8,"roots_saved"),("save_patched_for_txn",9,"patched_saved")]:
        i=s.index("fn "+name+"(")
        j=s.index("let old =",i)
        inserted="self.state.txn.inserted(key)" if tag==6 else "false"
        s=s[:s.index("if !self.state.txn.active",i)]+f"""
        if txn_k::la_txn_capture({tag},self.state.txn.active,{inserted},
            self.state.txn.{marks}.contains(&key),true).unwrap()==0 {{return;}}
        self.state.txn.{marks}.insert(key);
        """+s[j:]
    s=s.replace("if !self.state.txn.active || self.state.txn.legacy_saved {",
        "if txn_k::la_txn_capture(11,self.state.txn.active,false,self.state.txn.legacy_saved,self.state.accepted.is_some()).unwrap()==0 {")
    s=s.replace("if !local_only {","let effect=txn_k::la_txn_leaf_effect(local_only,contract_changed,self.tree.parent(key).is_some()).unwrap(); if effect==1 {")
    s=s.replace("} else if contract_changed {","} else if effect==2 {")
    s=change(s,"        if let (Some(old), Some(i)) = (old_parent, old_index)", "        let old_parent_epoch =", """
        let same=old_parent==Some(parent);
        let ops=txn_k::la_txn_move_effects(old_parent.is_some(),same,
            self.state.accepted_roots.contains_key(&key),self.state.txn.active).unwrap();
        if let Some((old,i))=old_parent.zip(old_index) {
            if let Some(mark)=self.state.bookmarks.get_mut(&old) {
                let mut bounds=[0;2];
                assert!(txn_k::la_txn_changed_range(i as u64,index as u64,same,cfg!(txn_checked),&mut bounds).unwrap(),"attempt to add with overflow");
                mark.txn_changed(old,bounds[0] as usize,bounds[1] as usize);
            }
        }
        if ops&1!=0 {
            self.forget_parent_run(key);
            if let Some(mark)=self.state.bookmarks.get_mut(&parent) {mark.txn_changed(parent,index,usize::MAX);}
        }
""")
    s=s.replace("if self.state.txn.active {\n            self.state.txn.undo.push(TxnUndo::Reparent", "if ops&8!=0 {\n            self.state.txn.undo.push(TxnUndo::Reparent")
    s=s.replace("if old_parent.is_none() && self.state.accepted_roots.contains_key(&key) {","if ops&2!=0 {")
    s=s.replace("if op != parent {","if ops&4!=0 {")
    s=s.replace("if !removing.removed.orphaned() {","let next=txn_k::la_txn_removal(true,removing.removed.orphaned(),self.state.txn.active,false).unwrap(); if next==1 {")
    s=s.replace("if self.state.txn.active {\n            self.state.txn.undo.push(TxnUndo::Remove","if next==2 {\n            self.state.txn.undo.push(TxnUndo::Remove")
    s=s.replace("if let Some(removing) = self.removing.take() {","if txn_k::la_txn_removal(self.removing.is_some(),false,self.active,true).unwrap()==4 {let removing=self.removing.take().unwrap();")
    for old,new in [("i % 32 == 0","txn_k::la_txn_walk_charge(i as u64,true).unwrap()"),
                    ("walked % LEVELS == 0","txn_k::la_txn_walk_charge(walked as u64,false).unwrap()"),
                    ("depth % LEVELS == 0","txn_k::la_txn_walk_charge(depth as u64,false).unwrap()")]:
        s=s.replace(old,new)
    s=change(s,"                    if let Some(parent) = w.stack.last_mut() {","                        self.state.recycle_work(w);","""
                    let prior=w.stack.last().and_then(|p|p.provisional);
                    let mut merged=[0];
                    let ops=txn_k::la_txn_frame_handoff(w.stack.is_empty(),self.registry.is_default(),
                        prior.map_or(0,|v|v.0),provisional.map_or(0,|v|v.0),prior.is_some(),
                        provisional.is_some(),&mut merged).unwrap();
                    if ops&8!=0 {w.stack.last_mut().unwrap().provisional=Some(EstimateRevision(merged[0]));}
                    if ops&2!=0 {w.recycle_frame(frame.solver_id,frame.solver);}
                    if ops&4!=0 {
""")
    assert s.count("mark.changed(")==2
    s=s.replace("mark.changed(","mark.txn_changed(p,")
    return s

def frame_events(s):
    s=s.replace("        let root_q = Question { solver, node, kind };","""
        let waiting=[self.state.session,self.state.generation,self.state.serial];
        let root_q = Question { solver, node, kind };""")
    s=s.replace("                let answer = self.step_until_answer(budget, counts);","""
                let answer=self.step_until_answer(budget,counts).map(|a|a.map(|answer|
                    txn_deliver(waiting,&self.state,answer,None).0));""")
    s=s.replace("                    w.answer = Some(Ok(answer));","""
                    let (answer,proof)=txn_deliver([self.state.session,self.state.generation,self.state.serial],
                        &self.state,answer,proof);
                    w.answer=Some(Ok(answer));""")
    s=change(s, "                let (cold_q, cold_leaf) = w.cold_obs.take_counts();",
             "                    let ans = w.answer.take()", """
                let (q,l)=w.cold_obs.take_counts();
                txn_count_work(counts,budget,0,q,l);
                if txn_k::la_txn_work_event(5,budget.remaining,w.stack.is_empty(),true).unwrap()==6 {
""")
    s=change(s,"                    counts.child_questions = counts.child_questions.saturating_add(1);",
             "                    let mut w = self.state.current.take()", """
                    #[cfg(debug_assertions)]
                    let leaf=u32::from(self.tree.has_measured_leaf(q.node));
                    #[cfg(not(debug_assertions))]
                    let leaf=0;
                    txn_count_work(counts,budget,0,1,leaf);
""")
    s=change(s,"                    let (cold_q, cold_leaf) = w.cold_obs.take_counts();",
             "                    self.state.current = Some(w);", """
                    let (q,l)=w.cold_obs.take_counts();
                    txn_count_work(counts,budget,0,q,l);
""")
    s=s.replace("if budget.remaining == 0 {","if txn_k::la_txn_work_event(1,budget.remaining,false,true).unwrap()==1 {")
    s=s.replace("if self.shape_sync(&mut w, inputs) {","let ok=self.shape_sync(&mut w,inputs); if txn_k::la_txn_work_event(6,budget.remaining,false,ok).unwrap()==0 {")
    s=s.replace("counts.spent = counts.spent.saturating_add(budget.spent - before);","txn_count_work(counts,budget,budget.spent-before,0,0);")
    return s+"""
fn txn_deliver(waiting:[u64;3],state:&crate::job::JobState,answer:FrameAnswer,proof:Option<HeightProof>)
    ->(FrameAnswer,Option<HeightProof>) {
    let (kind,id,min,max)=match answer {
        FrameAnswer::Layout(f)=>(1,f.0,0,0),
        FrameAnswer::Intrinsic(s)=>(2,0,s.min_content.raw(),s.max_content.raw())
    };
    let mut result=[0;2];
    match txn_k::la_txn_deliver(&waiting,state.session,state.generation,state.serial,
        kind,id,proof.map_or(0,|p|1+p as u32),min,max,&mut result).unwrap() {
        1=>(FrameAnswer::Layout(FragmentId(result[0])),
            [None,Some(HeightProof::Definite),Some(HeightProof::Measured),Some(HeightProof::Unproved)][result[1] as usize]),
        2=>(FrameAnswer::Intrinsic(MinMaxSizes{min_content:LayoutUnit::from_raw(result[0] as i32),
            max_content:LayoutUnit::from_raw(result[1] as i32)}),None),
        _=>panic!("stale isolated answer")
    }
}
fn txn_count_work(counts:&mut RevalidationResult,budget:&mut Budget,spent:u32,q:u32,l:u32) {
    #[cfg(debug_assertions)]
    let mut totals=[counts.spent,counts.child_questions,counts.measured_leaf_questions,budget.layout_work.child_questions];
    #[cfg(not(debug_assertions))]
    let mut totals=[counts.spent,counts.child_questions,0,0];
    assert!(txn_k::la_txn_work_counts(spent,q,l,&mut totals).unwrap());
    counts.spent=totals[0]; counts.child_questions=totals[1];
    #[cfg(debug_assertions)]
    {counts.measured_leaf_questions=totals[2]; budget.layout_work.child_questions=totals[3];}
}
"""
