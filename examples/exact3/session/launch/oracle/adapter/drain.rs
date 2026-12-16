    let mut step=0;
    let mut ended=None;
    let mut result=None;
    let mut handles=Some(handles);
    let mut inbox=Some(inbox);
    loop {
        step=k::ses_launch_drain(step,closing.is_some()).unwrap();
        match step {
            1=>handles.as_mut().unwrap().join(),
            2=>for msg in inbox.as_ref().unwrap().try_iter() {
                let jobs=handles.as_mut().unwrap();
                match msg {
                    Msg::Opened(handle,task,verdict,finished)=>{
                        hosts.adopt(*task);
                        jobs.finish(&handle,verdict,finished);
                    }
                    Msg::Verified(handle,verdict,finished)=>jobs.finish(&handle,verdict,finished),
                    _=>{}
                }
            },
            3=>{
                drop(state.board.take());
                if let Some((dir,_))=&state.board_config {let _=std::fs::remove_dir(dir);}
            }
            4=>ended=Some(hosts.close()),
            5=>while let Some((seq,w))=waiting.pop() {
                let _=w.tell.send(refused(seq,Code::Closed,CLOSED));
            },
            6=>while let Some((seq,h))=held.pop() {
                let _=h.tell.send(reply(state.checkpoint(),seq,h.result));
            },
            7=>drop(carried.take()),
            8=>for stream in streams.values() {
                let _=stream.shutdown(std::net::Shutdown::Read);
            },
            9=>drop(inbox.take()),
            10=>drop(handles.take()),
            11=>{
                let left=state.engine.end();
                let hosts=ended.take().unwrap();
                result=Some(if k::ses_launch_end(left.unsaved as u64,left.unstored_replies as u64,left.store_close.is_some()).unwrap() {
                    api::Answer::Unsaved{hosts,ended:left}
                }else{api::Answer::Closed(hosts)});
            }
            12=>return closing.map(|close| {
                let reply=reply(state.checkpoint(),close.seq,Ok(result.unwrap()));
                (close,reply)
            }),
            _=>unreachable!(),
        }
    }
