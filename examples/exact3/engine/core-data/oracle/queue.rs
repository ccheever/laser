#[test]
fn cd_send_trace() {
    use exact_plan::builder::PlanBuilder;
    for (id,mode) in [(1,MutationMode::Queue),(2,MutationMode::Parallel),(3,MutationMode::Newest)]{
        for n in [1,3,64,65,66]{
            let mut b=PlanBuilder::default();
            let source=b.str("source");
            let r=b.resource("feed","read",&[],TypesId(0),None);
            let m=b.mutation("save",SlotsId(0),TypesId(0));
            b.mutation_refreshes(m,&[r]);
            b.set_mutation_mode(m,mode);
            let p=b.plan();
            let mut data:Data=Data{mutations:vec![Mutation::default()],refresh_writers:vec![0],next:1,due:Deadlines::new(1),..Default::default()};
            let sends=(0..n).map(|pc| Send{index:0,pc,source,args:vec![Value::Number(pc as f64)]}).collect();
            let changes=match data.mutations(p,sends,BTreeSet::new(),None,None){
                Ok(v)=>v,
                Err(CoreFault::BudgetExceeded)=>{println!("CDV sends {id} {n} false 0 0 0 0 0 0");continue}
                Err(_)=>panic!()
            };
            let mut core=exact_core::CoreSession::new(7);
            let draft=core.turn(|t|data.prepare(p,t,BTreeMap::new(),changes,&|_|unreachable!())).unwrap();
            data.install(draft,2.);
            let active=data.mutations[0].active.len();
            let waiting=data.waiting(0);
            let released=data.issued.len();
            let cancellations=data.cancelled.len();
            let writers=data.refresh_writers[0];
            let cap=data.mutations[0].active[0].0;
            let changes=data.mutations(p,vec![],BTreeSet::new(),None,Some((cap,Ok(Value::Number(4.))))).unwrap();
            let draft=core.turn(|t|data.prepare(p,t,BTreeMap::new(),changes,&|_|unreachable!())).unwrap();
            data.install(draft,6.);
            let after=match data.due(){Some((_,Due::Queue(0)))=>2,None=>0,_=>panic!()};
            println!("CDV sends {id} {n} true {active} {waiting} {released} {cancellations} {writers} {after}");
        }
    }
}
