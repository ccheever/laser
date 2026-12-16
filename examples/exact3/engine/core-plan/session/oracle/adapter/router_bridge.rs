    let mut routes=None;
    let mut router=None;
    let mut check=None;
    let mut journal=Vec::<String>::new();
    let mut refused=None;
    let mut warning=None;
    let mut phase=0;
    let mut reply=false;
    loop {
        phase=port::native::ffi::cp_session_router_step(
            p.router.is_some(),links.routes.is_some(),launch_rooted.is_some(),phase,reply,
        ).unwrap();
        reply=match phase {
            0=>break,
            1|2=>{
                let link=links.routes.unwrap();
                let launch=if phase==1 {link.launch}else{launch_rooted.unwrap()};
                match launch(p,location) {
                    Ok((table,value))=>{
                        routes=Some(table);
                        router=Some(value);
                        check=Some(link);
                        true
                    }
                    Err(e)=>{refused=Some(e);false}
                }
            }
            3=>check_router(check.unwrap(),p,routes.as_ref().unwrap(),router.as_ref().unwrap()),
            4=>{warning=routes.as_ref().unwrap().launch_refusal().map(String::from);warning.is_some()},
            5=>{
                journal.push(warning.unwrap());
                break;
            }
            6=>return Err("link the declared router".into()),
            7=>return Err(refused.unwrap()),
            8=>return Err("the route link refuses the launch router".into()),
            _=>panic!("invalid launch phase {phase}"),
        };
    }
