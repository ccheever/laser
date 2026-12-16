        let (event,text)=match w.lines.recv_timeout(timeout){
            Ok(line)=>(0,line),
            Err(RecvTimeoutError::Timeout)=>(1,String::new()),
            Err(RecvTimeoutError::Disconnected)=>(2,String::new()),
        };
        let publish=|event,text:&str|{
            let mut pair=states.lock().unwrap();
            let (rows,loans)=&mut *pair;
            accept(rows,i,event,&tests[i],text,&mut loans[i])
        };
        match publish(event,&text){
            0=>{},
            1|2=>{
                let mut w=current.take().unwrap();
                let _=w.child.kill();
                let _=w.child.wait();
            }
            3=>{
                let mut w=current.take().unwrap();
                let status=w.child.wait().map(|s|s.to_string()).unwrap_or_default();
                assert_eq!(publish(3,&status),0);
            }
            _=>unreachable!(),
        }
