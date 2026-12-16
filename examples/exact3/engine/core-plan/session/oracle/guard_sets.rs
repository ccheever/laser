mod guard_sets {
    use std::collections::BTreeSet;

    struct Plan { route_guards: Vec<()> }
    struct State { settled_guard_resources: BTreeSet<usize> }
    struct Host { plan: Plan }

    fn emit(trace:&str, op:u32, input:&[u64], result:&[u64]) {
        super::record(trace,op,"",&[],input,0,result);
    }
    fn observe(trace:&str, keys:&BTreeSet<usize>, pending:bool) {
        for id in [0,1,4,8,usize::MAX] {
            emit(trace,163,&[id as u64,pending as u64],&[keys.contains(&id) as u64]);
        }
    }

    impl Host {
        fn turn(&self, trace:&str, state:&mut State, mut did_reset:bool, is_reset:bool, accept:bool) {
            emit(trace,161,&[did_reset as u64,(!self.plan.route_guards.is_empty()) as u64],&[]);
            let mut settled_view=include!("guard_begin.rs");
            observe(trace, &settled_view, true);
            for resource in [8,0,8,usize::MAX] {
                include!("guard_insert.rs");
                emit(trace,162,&[resource as u64],&[]);
            }
            observe(trace,&state.settled_guard_resources,false);
            observe(trace,&settled_view,true);
            include!("guard_redirect.rs");
            if is_reset { emit(trace,165,&[],&[]); }
            assert!(did_reset || !is_reset);
            observe(trace,&settled_view,true);
            let next_settled_guard_resources=settled_view;
            if accept { include!("guard_publish.rs"); }
            emit(trace,164,&[accept as u64],&[]);
            observe(trace,&state.settled_guard_resources,false);
        }
    }

    pub fn cases(plan:&exact_plan::Plan) {
        for mask in 0..16 {
            let trace=&format!("guard_bank_{mask}");
            let session=super::launch(trace,plan,0.,true).unwrap();
            assert!(session.open_modals().is_some());
            let host=Host { plan:Plan{route_guards:vec![();mask&1]} };
            let mut state=State { settled_guard_resources:BTreeSet::new() };
            for id in [4,usize::MAX,1,4] {
                state.settled_guard_resources.insert(id);
                emit(trace,160,&[id as u64],&[]);
            }
            host.turn(trace,&mut state,mask&2!=0,mask&4!=0,mask&8!=0);
            host.turn(trace,&mut state,false,false,true);
            host.turn(trace,&mut state,true,false,false);
        }
    }
}
