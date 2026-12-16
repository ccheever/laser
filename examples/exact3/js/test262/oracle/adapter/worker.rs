        let response=match w.lines.recv_timeout(timeout){
            Ok(line)=>Ok(read_reply(&tests[i],&line)),
            Err(e)=>Err(e),
        };
        let event=match response{
            Ok(_)=>0,
            Err(RecvTimeoutError::Timeout)=>1,
            Err(RecvTimeoutError::Disconnected)=>2,
        };
        let action=crate::ffi::t262_worker(event,matches!(response,Ok(Ok(_)))).unwrap();
        let state=match action{
            0=>response.unwrap().unwrap(),
            1|2=>{
                let mut w=current.take().unwrap();
                let _=w.child.kill();
                let _=w.child.wait();
                if action==1 {response.unwrap().unwrap_err()} else {State::TimedOut}
            }
            3=>{
                let mut w=current.take().unwrap();
                let status=w.child.wait().map(|s|s.to_string()).unwrap_or_default();
                State::Trapped(format!("crash: {status}"))
            }
            _=>unreachable!()
        };
