mod url_reference {
    use exact_core_eval::routes as exact_route;
    include!("wire.rs");
    use exact_core::CoreFault;
    use exact_core_plan::ActionError;
    use exact_plan::Value;
    pub fn select(plan: &Plan, routes: Option<&exact_route::Routes>, name:&str, arg: Option<Value>, reset:bool, guards: bool) -> Result<Option<Vec<Value>>,()> {
        let mut commands = vec![(name.to_owned(),arg.into_iter().collect::<Vec<_>>())];
        let refuse=|_:ActionError,_:CoreFault| ();
        include!("url_reference.rs");
        Ok(commands.pop().map(|(_,args)|args))
    }
}

fn window_commands() {
    let source=include_str!("urls.contract");
    let p=Plan::decode(&contract::compile(source).unwrap().encode()).unwrap();
    let routes=exact_core_eval::routes::Routes::new(&p).unwrap();
    let plan=url_reference::Wire::plan(&p).unwrap().current(&routes.table).unwrap();
    let columns:Vec<u64>=plan.0.iter().copied().map(u64::from).collect();
    let input="/old/7";
    let name="openWindow";
    for mask in 0..16 {
        let (routed,has,reset,guards)=(mask&1!=0,mask&2!=0,mask&4!=0,mask&8!=0);
        for cmd in [name,"openwindow","openWindow!","close"] {
            let arg=if has {Value::str(input)} else {Value::Bool(true)};
            let seen=url_reference::select(&p,routed.then_some(&routes),cmd,Some(arg.clone()),reset,guards);
            let first=url_reference::select(&p,routed.then_some(&routes),cmd,Some(arg.clone()),false,false);
            let status=match first {
                Err(())=>2,
                Ok(Some(values))=>u64::from(values[0]!=arg),
                _=>unreachable!(),
            };
            let args=[routed as u64,has as u64,0,reset as u64,guards as u64];
            record("window_command",97,cmd,&[],&args,0,&[status]);
            if let Ok(result)=seen {
                record("window_command",97,cmd,&[],&[args[0],args[1],1,args[3],args[4]],0,&[if result.is_none(){3}else{0}]);
            }
        }
    }
    for raw in ["/","/old/7","/i/7","/i/42?flag=true","/i/42?q=a%20b","/i/04?sort=Top","/i/a",
                "/i/-1","/i/42?flag=1","/i/2?x=y","/p/intro","/p/unknown","/s","/f","/c",
                "","/missing","/i/%ff","/i/%","/i/99#hash","/i/2?q=字","/i/2?q=a&q=b"] {
        let checked=url_reference::select(&p,Some(&routes),name,Some(Value::str(raw)),false,false);
        let mut text=raw.as_bytes().to_vec();
        let status=if let Ok(Some(args))=checked {
            text.extend_from_slice(args[0].as_str().unwrap().as_bytes());
            0
        } else {2};
        record_bytes("canonical_url",98,&text,&columns,&[raw.len() as u64],status,&[]);
    }
    let mut session=launch_at("route_window",&p,0.,true,"/").unwrap();
    session.action(ActionsId(0),&[Value::Number(7.)]).unwrap();
    assert_eq!(session.commands().len(),1);
    let (cmd,args)=&session.commands()[0];
    assert_eq!(cmd,"openWindow");
    assert_eq!(args[0].as_str(),Some("/i/7"));
}
