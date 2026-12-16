        use crate::ah_k as k;
        let mut op=k::ah_app_begin().unwrap();
        let mut plan=None;
        let mut result=None;
        loop {
            let ok=match op {
                1=>{
                    let decoded=exact_plan::Plan::decode(plan_bytes);
                    let ok=decoded.is_ok();
                    plan=Some(decoded);
                    ok
                }
                2=>{
                    result=Some(exact_core_engine::ExactApp::new(plan.take().unwrap().unwrap()));
                    true
                }
                3=>return Ok(Self{app:result.unwrap()}),
                0=>return Err(plan.unwrap().err().unwrap().to_string()),
                _=>unreachable!(),
            };
            op=k::ah_app_reply(op,ok).unwrap();
        }
