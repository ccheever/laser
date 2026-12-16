"""Replace scheduling and charging, retaining the provider calls at the boundary."""
from workspace import method
from pathlib import Path

def span(s,start,end,body):
    left=s.index(start)
    right=s.index(end,left+len(start))
    return s[:left]+body+s[right:]

def install(text):
    s=text
    s=span(s,"        let (f_proof, f_prov) = arena.with(id, |f| {","            let cloned = arena.with(id, |f| Fragment {","""
        let (f_proof,f_prov,plan)=arena.with(id,|f|{
            let action=jobs_k::ffi::la_jobs_finish_plan(space.0,epoch.0,f.key.0.0,f.key.1.0,
                         f.provisional.is_some(),provisional.is_some(),evict_older).unwrap();
            if action==0 {assert_eq!(f.key,(space,epoch)); unreachable!()}
            (f.proof,f.provisional,action)
        });
        let provisional=match plan&3 {1=>f_prov,2=>provisional,_=>unreachable!()};
        let id=if plan&3==2 {
""")
    s=s.replace("if evict_older && epoch.0 != 0 {","if plan&4!=0 {")
    s=span(s,'finished!(self, "start", "batch of writes", "layout");','        let mut work = self.state.work();','''finished!(self, "start", "batch of writes", "layout");
        let mut serial=[0];
        let status=jobs_k::ffi::la_jobs_enter(self.state.serial,self.state.current.is_some(),&mut serial).unwrap();
        if status==1 {return Err(LayoutRefusal::Busy)}
        let mut left=self.writes.len();
        let applied=self.apply_writes(&mut left);
        if status==2 {panic!("job counter exhausted")}
        self.state.serial=serial[0];
''')
    s=s.replace("parent.provisional.max(f_prov)", "merge_revision(parent.provisional,f_prov)")
    s=s.replace("parent.provisional.max(provisional)", "merge_revision(parent.provisional,provisional)")
    s=method(s,"pool_slot",body="""
        let slot=jobs_k::ffi::la_jobs_pool(solver as u32).unwrap();
        (slot!=3).then_some(slot as usize)
    """)
    s=s.replace("self.frame_pool[slot].len() < MAX_POOLED_FRAMES",
                "jobs_k::ffi::la_jobs_can_pool(solver as u32,u32::try_from(self.frame_pool[slot].len()).unwrap()).unwrap()")
    s=s.replace("self.state.cancellations.saturating_add(1)","jobs_k::ffi::la_jobs_cancelled(self.state.cancellations).unwrap()")
    s=span(s,"let protected = self.state.cancellations","        self.cancel();",'''let w=self.state.current.as_ref();
        if jobs_k::ffi::la_jobs_hold(w.is_some(),w.is_some_and(|w|w.batch.is_some()),
            w.is_some_and(|w|w.posting.is_some()),w.map_or(0,|w|crate::job::job_count(w.requested)),
            w.map_or(0,|w|crate::job::job_count(w.received)),self.state.cancellations).unwrap(){
            return WriteDisposition::Queued;
        }
''')
    s=span(s,"if q.solver == Solver::Block","        let caller = work",'''if jobs_k::ffi::la_jobs_route(q.solver as u32,
            q.solver==Solver::Block && self.tree.style(q.node).establishes_columns(),
            work.stack.last().is_some_and(|f|f.node==q.node)).unwrap()==Solver::Columns as u32 {
            q.solver=Solver::Columns;
        }
''')
    s=method(s,"step_frame",body=Path(__file__).with_name("step.rs").read_text())
    s=span(s,"while budget.remaining > 0 {","                let mut w = self.state.current.take().unwrap();",'''loop {
            let state=&self.state;
            let w=state.current.as_ref();
            let mut credit=[budget.remaining,budget.spent];
            let action=jobs_k::ffi::la_jobs_action(&mut credit,
                state.shaping.as_ref().is_some_and(|s|!s.tables().checking.is_empty()),
                w.is_some(),w.is_some_and(|w|w.batch.is_some()),w.is_some_and(|w|w.posting.is_some()),
                w.is_some_and(|w|w.received<w.requested),w.is_some_and(|w|w.stack.is_empty()),
                w.is_some_and(|w|w.diff.is_some()),
                state.reclaim_next && (state.arena.has_pending_releases() || !state.retired.borrow().is_empty()),
                w.is_some_and(|w|w.root_cold.is_some())).unwrap();
            [budget.remaining,budget.spent]=credit;
            if action==0 {break}
            if action==1 { self.check_shape(); continue; }
            if action==2 {
                let mut all=self.writes.len();
                if (all==0 && !self.applying) || self.apply_writes(&mut all) {
                    self.drain_releases(RELEASE_PER_CHARGE);
                }
                return Poll::Yielded;
            }
            if (3..=6).contains(&action) {
''')
    s=s.replace("if let Some(batch) = &mut w.batch {\n                    budget.charge(1);","if action==3 { let batch=w.batch.as_mut().unwrap();")
    s=s.replace("if w.posting.is_some() {\n                    budget.charge(1);","if action==4 {")
    s=s.replace("if w.received < w.requested {","if action==5 {")
    s=span(s,"if self.state.reclaim_next\n","                self.drain_releases(RELEASE_PER_CHARGE);","if action==7 {\n")
    s=s.replace("if let Some(kind) = self.state.current.as_mut().unwrap().root_cold.take() {","if action==8 { let kind=self.state.current.as_mut().unwrap().root_cold.take().unwrap();")
    s=s.replace('let edits = self.tree.mutations().expect("patched trees accept writes");',"""
            let edits=self.tree.mutations();
            if jobs_k::ffi::la_jobs_mutability(edits.is_some(),true).unwrap()==1 {panic!("patched trees accept writes")}
            let edits=edits.unwrap();""")
    s=s.replace("match (answer, input) {","""if jobs_k::ffi::la_jobs_answer_route(matches!(answer,FrameAnswer::Layout(_)),matches!(input,CacheInput::Box(..)),false).unwrap()==0 {panic!("solver answered a different question")}
        match (answer, input) {""")
    s=s.replace("let Some(Ok(FrameAnswer::Layout(root))) = w.answer.take() else {","""let answer=w.answer.take();
                    if !jobs_k::ffi::la_jobs_root_answer(matches!(answer,Some(Ok(_))),matches!(answer,Some(Ok(FrameAnswer::Layout(_))))).unwrap(){unreachable!("root must answer a layout question")}
                    let Some(Ok(FrameAnswer::Layout(root))) = answer else {""")
    s=method(s,"apply_writes",body="""
        let mut state=[crate::job::job_count(*batch),self.applying.into(),0,0];
        let mut action=0;
        let mut reply=0;
        loop {
            action=jobs_k::ffi::la_jobs_turn(&mut state,action,reply).unwrap();
            *batch=state[0] as usize;
            self.applying=state[1]!=0;
            reply=match action {
                1=>{
                    let edits=self.tree.mutations();
                    if jobs_k::ffi::la_jobs_mutability(edits.is_some(),false).unwrap()==2 {panic!("queued writes require a mutable tree")}
                    edits.unwrap().begin_turn();0
                },
                2=>match self.writes.pop_front(){Some(edit)=>{edit(&mut self.tree);1},None=>0},
                3=>self.tree.mutations().map_or(0,|e|crate::job::job_count(e.removed_nodes().len())),
                4=>{
                    let edits=self.tree.mutations().unwrap();
                    for node in edits.removed_nodes().drain(state[3] as usize..){
                        self.state.caches.remove(&node);
                        self.state.leaf_memos.remove(&node);
                        self.state.arena.clear_natural(&node);
                    }
                    0
                },
                5=>return false,
                6=>{
                    let tree=&self.tree;
                    self.state.arena.evict_column_records(|node|tree.contains(node) && tree.style(node).establishes_columns());
                    return true
                },
                _=>unreachable!()
            };
        }
    """)
    s=method(s,"retire_one",body="""
        self.pending_ask=None;
        loop {
            match jobs_k::ffi::la_jobs_retire_work(self.posting.is_some(),self.stack.last().is_some_and(|f|!f.shaping.is_empty()),!self.stack.is_empty(),self.diff.is_some()).unwrap(){
                1=>self.posting.take().unwrap().close(arena),
                2=>{self.stack.last_mut().unwrap().shaping.pop();return false},
                3=>{let f=self.stack.pop().unwrap();if let CacheInput::Box(_,space,_)=f.input{arena.release_space(space)}return false},
                4=>{self.diff=None;return false},
                5=>{self.clear_answer(arena);if let Some(root)=self.root.take(){arena.release(root)}return true},
                _=>unreachable!()
            }
        }
    """)
    s=span(s,"        if !self.tree.contains(q.node) {","        let writing = match &q.kind", """        let present=self.tree.contains(q.node);
        let root=work.stack.is_empty();
        let unread=present && root && self.tree.has_unread_keywords(q.node);
""")
    s=span(s,"        if writing.mode.is_unsupported() {","        self.tree.check_subtree(q.node)?;", """        match jobs_k::ffi::la_jobs_admit(present,root,unread,writing.mode.is_unsupported()).unwrap(){
            0=>{},
            5=>return Err(LayoutRefusal::UnknownNode),
            6=>return Err(LayoutRefusal::UnsupportedWritingMode),
            7=>return Err(LayoutRefusal::MisplacedFlexItemKeywords),
            _=>unreachable!()
        }
""")
    s=method(s,"is_default",body="""
        let present=self.configured.is_some();
        let active=present && self.configured_active.as_ref().is_some_and(|f|f());
        jobs_k::ffi::la_jobs_default(present,self.configured_active.is_some(),active).unwrap()
    """)
    s=method(s,"factory",body="""
        [self.block,self.flex,self.grid,self.table,self.sticky,self.columns,self.shapes,self.balance]
          [jobs_k::ffi::la_jobs_factory(0,solver as u32,0,false,false,false,0).unwrap() as usize]
    """)
    s=s.replace("let Some(leaf) = self.registry.leaf else {","""let node=u64::from(q.node.index)|(u64::from(q.node.generation)<<32);
            let selected=jobs_k::ffi::la_jobs_factory(node,q.solver as u32,question_tag(&q.kind),
                self.registry.configured.is_some(),true,self.registry.leaf.is_some(),0).unwrap();
            let leaf=match selected {9=>self.registry.leaf.unwrap(),11=>{""")
    s=s.replace('return Err(LayoutRefusal::UnlinkedSolver("measured leaf"));\n            };',
                'return Err(LayoutRefusal::UnlinkedSolver("measured leaf"));\n            },_=>unreachable!()};')
    s=method(s,"frame_non_leaf",body="""
        let mut response=0;
        let mut answer=None;
        let node=u64::from(question.node.index)|(u64::from(question.node.generation)<<32);
        loop {
            match jobs_k::ffi::la_jobs_factory(node,question.solver as u32,question_tag(&question.kind),self.configured.is_some(),false,false,response).unwrap(){
                8=>{answer=self.configured.as_ref().unwrap()(question);
                    response=match answer{None=>1,Some(Ok(_))=>2,Some(Err(_))=>3};},
                10=>return answer.unwrap(),
                slot=>return [self.block,self.flex,self.grid,self.table,self.sticky,self.columns,self.shapes,self.balance][slot as usize](question.node,&question.kind)
            }
        }
    """)
    s=span(s,"                    if self.apply_writes(&mut batch.left)", "                    // One call applies", """
                    let applied=self.apply_writes(&mut batch.left);
                    match jobs_k::ffi::la_jobs_batch_result(applied,batch.root.is_some()).unwrap(){
                        0=>{},
                        1=>{
                            let root=w.batch.take().unwrap().root.unwrap();
                            if let Err(e)=self.ask(&mut w,root,None){return self.refuse(w,e)}
                        },
                        2=>{w.batch=None;let receipt=w.diff.as_mut().unwrap().kept();return self.accept(w,receipt)},
                        _=>unreachable!()
                    }
""")
    pos=s.index("                FrameStep::Finish(mut answer)")
    body=s[pos:].replace("match (answer, frame.input) {","""let route=jobs_k::ffi::la_jobs_answer_route(matches!(answer,FrameAnswer::Layout(_)),matches!(frame.input,CacheInput::Box(..)),provisional.is_some()).unwrap();
                    match (route,answer, frame.input) {""",1)
    body=body.replace("(FrameAnswer::Layout(id), CacheInput::Box(kind, space, epoch))","(1|2,FrameAnswer::Layout(id), CacheInput::Box(kind, space, epoch))",1)
    body=body.replace("(FrameAnswer::Intrinsic(s), CacheInput::Intrinsic(k))","(3|4,FrameAnswer::Intrinsic(s), CacheInput::Intrinsic(k))",1)
    body=body.replace("if provisional.is_none() {","if route==1 {",1).replace("if provisional.is_none() {","if route==3 {",1)
    body=span(body,"                    if let Some(parent) = w.stack.last_mut() {","                    if self.registry.configured.is_none() {","""
                    answer=publish_frame(w.stack.last_mut(),frame.input,answer,proof,provisional);
""")
    s=s[:pos]+body
    return s.replace("const WRITES_A_CALL: usize = 64;","").replace("const MAX_POOLED_FRAMES: usize = 4;","")
