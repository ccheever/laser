    use exact_session_host::lease::{Holder,Lease};
    let emit=|name:&str,args:Value,answer:Value|println!("{}",json!(["policy",name,args,answer]));
    for line in ["ready","\nready ","attached\r\n","\u{2002}attached\u{3000}","at tached",""," ","Ready","read!","attacheD","error 💥"]{
        let at=line.len()-line.trim_start().len();
        emit("ready",json!([line]),json!([(!start(line)) as u32,((at as u64)<<32)|line.trim().len() as u64]));
    }
    for &v in Verdict::ALL {
        let mut t=turn(0,v,0.);
        for (delivery,ticket,wanted) in [(true,0,Some(0)),(true,1,Some(0)),(false,1,Some(1)),(true,0,None)] {
            if delivery {t.cause=Cause::Deliver(ticket)} else {t.cause=Cause::Event(Event::Back)}
            emit("settle",json!([v as u32,delivery,ticket,wanted.is_some(),wanted.unwrap_or(0)]),json!(accepted(&t,wanted)));
        }
    }
    for line in ["","éx💾"] {
        for first in 0..=line.len()+1 {
            for end in 0..=line.len()+1 {
                emit("inspect",json!([line,first,end]),json!(line.get(first..end).is_some()));
            }
        }
    }
    for code in [Code::Closed,Code::OutOfOrder,Code::Malformed,Code::UnknownCheckpoint,Code::NotReproduced,Code::Missed,Code::NoHost,Code::Busy,Code::EditRefused]{
        let id=case(code);
        let tag=[ids::SESSION_NOT_RUNNING,ids::CLI_INTERNAL,ids::SESSION_UNKNOWN_CHECKPOINT,ids::SESSION_NOT_REPRODUCED,ids::SESSION_WAIT_MISSED,ids::CLI_HOST_UNSUPPORTED,ids::SESSION_REFUSED].iter().position(|x|x.name==id).unwrap();
        emit("refused",json!([code as u32]),json!(tag));
    }
    for i in [0,1,2,u64::MAX] {
        let h=api::WorkHandle{handle:"W1".into(),kind:"open".into(),host:"web".into(),url:"/".into(),
            started_at_ms:0,state:"running".into(),stage:"first scene".into(),stage_elapsed_ms:i,verdict:None};
        for all in [true,false] {
            let text=if all {listed(&h)}else{handle_outcome(h.clone(),"1.0".into()).text};
            emit("handles",json!([h.handle,h.kind,h.host,h.state,h.stage,all,i]),json!(text));
        }
        let expiry=(i%2==1).then_some(i);
        let l=Lease{resource:"app".into(),holder:Holder{session:"s".into(),app:"Notes".into(),pid:2,process:"".into()},
            taken_at_ms:i,expires_at_ms:expiry,alive:i>1};
        // Freeze expiry at zero for the clock-dependent contention prefix.
        let l=Lease{expires_at_ms:expiry.map(|_|0),..l};
        emit("leases",json!([l.contention(),i,expiry.is_some(),0,l.alive]),json!(lease(&l)));
        struct Cap {ticket:u64}
        let w=exact_engine_api::Work{capability:Cap{ticket:i},target:String::new(),method:"GET".into(),url:"/notes".into(),
            headers:vec![],body:vec![],forced:false,cacheable:false};
        emit("requests",json!([i,false,w.method,w.url,""]),json!(/*line*/));
        let c=api::Called{ticket:i,target:String::new(),source:"notes".into(),args:"[]".into(),settled:"held".into()};
        /*ticket*/
        emit("requests",json!([i,true,source,args,settled]),json!(/*call*/));
        for tickets in [vec![],vec![0,1,1,u64::MAX]] {
            let before=&tickets;
            emit("released",json!([true,i,tickets]),json!(/*fresh*/));
            emit("released",json!([false,i,tickets]),json!(/*mine*/));
        }
        for after in [0,1,u64::MAX] {
            let from=i;
            emit("input",json!([from,after]),json!(!(/*input*/)));
        }
    }
    for v in [Verdict::ReplyRefused,Verdict::CommitRefused]{
        for why in [None,Some(""),Some("cannot save 💾")]{
            let mut outcome=Outcome::default();
            report_reply_refusal(&mut outcome,v,why);
            emit("reply",json!([v as u32,why.is_some(),why.unwrap_or("")]),json!(outcome.text));
        }
    }
    for a in [false,true] {
        for b in [false,true] {
            let done=api::OpenVerdict{result:if a{Value::Null}else{json!({})},text:String::new(),
                findings:if b{vec![internal("")]}else{vec![]}};
            emit("wait_result",json!([a,b]),json!(/*refused*/));
            for host in ["ios","ios#","web","io","iOs"]{
                let texts=if a{vec![]}else{vec!["x"]};
                let named=b;
                let tag=if /*missing*/ {2}else if /*selected*/ {1}else{0};
                emit("show",json!([host,a,b]),json!(tag));
            }
            let mut result=exact_session::test_driver::TestResult::default();
            if a{result.failures.push(String::new())}
            if b{result.assertions.push(String::new())}
            let mut failed=3;
            result.failures.append(&mut result.assertions);
            /*failed*/;
            emit("authored_test",json!([a as u32,b as u32,3]),json!(failed));
            let session=["closed","running"][a as usize];
            emit("close",json!([a,b as u32]),json!((session=="closed") as u32+2*b as u32));
        }
    }
