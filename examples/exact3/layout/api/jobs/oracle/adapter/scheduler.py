"""Replace scheduling and charging, retaining the provider calls at the boundary."""
from workspace import method

def span(s,start,end,body):
    left=s.index(start)
    right=s.index(end,left+len(start))
    return s[:left]+body+s[right:]

def install(text):
    s=text
    s=span(s,'finished!(self, "start", "batch of writes", "layout");','        let mut work = self.state.work();','''finished!(self, "start", "batch of writes", "layout");
        let serial=jobs_k::ffi::la_jobs_enter(self.state.serial,self.state.current.is_some()).unwrap();
        if serial==0 {return Err(LayoutRefusal::Busy)}
        let mut left=self.writes.len();
        let applied=self.apply_writes(&mut left);
        self.state.serial=serial;
''')
    s=s.replace("parent.provisional.max(f_prov)", "merge_revision(parent.provisional,f_prov)")
    s=s.replace("parent.provisional.max(provisional)", "merge_revision(parent.provisional,provisional)")
    s=method(s,"pool_slot",body="""
        let slot=jobs_k::ffi::la_jobs_pool(solver as u32).unwrap();
        (slot!=3).then_some(slot as usize)
    """)
    s=s.replace("self.frame_pool[slot].len() < MAX_POOLED_FRAMES",
                "jobs_k::ffi::la_jobs_can_pool(solver as u32,self.frame_pool[slot].len() as u32).unwrap()")
    s=s.replace("self.state.cancellations.saturating_add(1)","jobs_k::ffi::la_jobs_cancelled(self.state.cancellations).unwrap()")
    s=span(s,"let protected = self.state.cancellations","        self.cancel();",'''let w=self.state.current.as_ref();
        if jobs_k::ffi::la_jobs_hold(w.is_some(),w.is_some_and(|w|w.batch.is_some()),
            w.is_some_and(|w|w.posting.is_some()),w.map_or(0,|w|w.requested.try_into().unwrap()),
            w.map_or(0,|w|w.received.try_into().unwrap()),self.state.cancellations).unwrap(){
            return WriteDisposition::Queued;
        }
''')
    s=s.replace("WRITES_A_CALL.min(*batch)","jobs_k::ffi::la_jobs_batch((*batch).try_into().unwrap()).unwrap() as usize")
    s=s.replace("removed.len().saturating_sub(WRITES_A_CALL)","removed.len()-jobs_k::ffi::la_jobs_batch(removed.len().try_into().unwrap()).unwrap() as usize")
    s=span(s,"if q.solver == Solver::Block","        let caller = work",'''if jobs_k::ffi::la_jobs_route(q.solver as u32,
            q.solver==Solver::Block && self.tree.style(q.node).establishes_columns(),
            work.stack.last().is_some_and(|f|f.node==q.node)).unwrap()==Solver::Columns as u32 {
            q.solver=Solver::Columns;
        }
''')
    s=span(s,"if remaining == budget.remaining {","        next\n",'''let mut b=[budget.remaining,budget.spent];
        jobs_k::ffi::la_jobs_frame_charge(&mut b,remaining).unwrap();
        [budget.remaining,budget.spent]=b;
''')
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
    return s
