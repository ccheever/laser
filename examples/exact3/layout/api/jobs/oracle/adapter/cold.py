from workspace import method
from scheduler import span

def install(s):
    s=s.replace("assert!(cur.remaining > 0,", "assert!(jobs_k::ffi::la_jobs_resume(cur.remaining).unwrap(),")
    s=s.replace("s.pass_serial.wrapping_add(1).max(1)","jobs_k::ffi::la_jobs_next_serial(s.pass_serial).unwrap()")
    s=s.replace("self.state.pass_serial.wrapping_add(1).max(1)","jobs_k::ffi::la_jobs_next_serial(self.state.pass_serial).unwrap()")
    s=s.replace("(mark.fragment == prev)","jobs_k::ffi::la_jobs_bookmark(true,mark.fragment.0,prev.0).unwrap()")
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
            let mut counts=[s.records.len().try_into().unwrap(),s.bookmarks.len().try_into().unwrap()];
            jobs_k::ffi::la_jobs_truncate(&mut counts,mark.0.try_into().unwrap(),mark.1.try_into().unwrap()).unwrap();
            s.records.truncate(counts[0] as usize);
            s.bookmarks.truncate(counts[1] as usize);
        }
    """)
    s=s.replace("if rec.child_run.is_some() {","""let action=|after| jobs_k::ffi::la_jobs_drain(rec.child_run.is_some(),rec.intrinsic_sizes.is_some(),rec.measure_unconstrained_block,after).unwrap();
            if action(0)==1 {""")
    s=s.replace("if let Some(sizes) = rec.intrinsic_sizes {","if action(1)==2 {let sizes=rec.intrinsic_sizes.unwrap();")
    s=s.replace("if rec.measure_unconstrained_block {","if action(2)==3 {")
    return s
