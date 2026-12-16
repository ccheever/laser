pub(super) fn check_all_tabs<const DATA:bool>(
    plan: &Plan, state: &State, changes: &BTreeMap<usize,Value>, settled: &BTreeSet<usize>,
    router: &exact_core_eval::routes::Router,
) -> TabGuardVerdict {
    let Some(routes)=state.routes.as_ref() else {return TabGuardVerdict::Allow};
    let sizes:Vec<_>=router.tabs.iter().map(|t|t.stack.len() as u32).collect();
    let mut c=[0;10];
    let mut req=0;
    let mut reply=0;
    loop {
        req=ffi::cp_data_guard_cursor(&mut c,&sizes,0,plan.routes.len() as u32,true,false,req,reply,0,false).unwrap();
        match req {
            1 => {
                let name=&router.tabs[c[2] as usize].stack[c[3] as usize].name;
                reply=match route_index(routes,name).map(|i|eval_route_rules::<DATA>(plan,state,changes,settled,i)) {
                    Some(SingleVerdict::Hold)=>1,
                    Some(SingleVerdict::Redirect(_))=>2,
                    _=>0,
                };
            }
            6 => return match c[8] {
                0=>TabGuardVerdict::Allow,
                1=>TabGuardVerdict::Hold,
                _=>TabGuardVerdict::Redirect,
            },
            _ => unreachable!(),
        }
    }
}

pub(super) fn evaluate_active_and_tabs<const DATA:bool>(
    plan: &Plan, state: &State, changes: &BTreeMap<usize,Value>, settled: &BTreeSet<usize>,
    candidate: &Value, was_holding:bool,
) -> GuardEval {
    let hold_slot=hold_slot(&state.route_guards);
    if state.route_guards.is_empty() { return GuardEval::Allow{hold_slot}; }
    let Some(routes)=state.routes.as_ref() else {return GuardEval::Allow{hold_slot}};
    let Some(mut router)=routes.router(candidate) else {return GuardEval::Allow{hold_slot}};
    let Some(orig)=exact_core_eval::routes::top(&router).cloned() else {return GuardEval::Allow{hold_slot}};
    let mut c=[0;10];
    let (mut req, mut reply, mut target, mut same)=(0,0,0,false);
    loop {
        let sizes:Vec<_>=router.tabs.iter().map(|t|t.stack.len() as u32).collect();
        let active=router.tabs.iter().position(|t|t.name==router.tab).unwrap_or(router.tabs.len());
        req=ffi::cp_data_guard_cursor(&mut c,&sizes,active as u32,plan.routes.len() as u32,
            false,was_holding,req,reply,target,same).unwrap();
        reply=0;
        match req {
            1=>{
                let name=&router.tabs[c[2] as usize].stack[c[3] as usize].name;
                if let Some(i)=route_index(routes,name) {
                    match eval_route_rules::<DATA>(plan,state,changes,settled,i) {
                        SingleVerdict::Allow=>(),
                        SingleVerdict::Hold=>reply=1,
                        SingleVerdict::Redirect(t)=>{
                            reply=2;
                            target=t as u32;
                            same=tab_root_name(&routes.table,t).is_none_or(|n|n==router.tab);
                        }
                    }
                }
            }
            2..=4=>{
                let top=exact_core_eval::routes::top(&router).map(|e|e.name.as_str()).unwrap_or("");
                let url=guard_redirect_url(plan,top,&orig.url,&orig.fragment,c[7] as usize);
                let (next,err)=match req {
                    2=>{
                        let ids:Vec<_>=routes.identity_queries().iter().map(String::as_str).collect();
                        exact_core_eval::routes::replace_entity(&routes.table,router.clone(),&url,&ids)
                    }
                    3=>exact_core_eval::routes::open(&routes.table,router.clone(),&url),
                    _=>exact_core_eval::routes::reset(&routes.table,router.clone(),&url),
                };
                reply=u32::from(err.is_some());
                if err.is_none() { router=next; }
            }
            5=>router.tabs[c[2] as usize].stack.truncate(c[3] as usize),
            6=>return match c[8] {
                0=>GuardEval::Allow{hold_slot},
                1=>GuardEval::Hold{hold_slot},
                2=>GuardEval::Redirect{router:routes.value(&router),hold_slot,is_reset:c[9]!=0},
                _=>GuardEval::Refused,
            },
            _=>unreachable!(),
        }
    }
}
