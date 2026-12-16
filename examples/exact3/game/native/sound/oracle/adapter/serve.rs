    let mut job=[0u64;3];
    let mut stream=None;
    for asked in asked {
        let (command,generation,mut make,on)=match asked{
            Asked::Open(g,m)=>(1,g,Some(m),false),
            Asked::Pause(on)=>(2,0,None,on),
            Asked::Close=>(3,0,None,false)
        };
        let mut observed=0;
        let mut failed=false;
        let mut started=None;
        loop {
            let op=crate::k::ns_worker(&mut job,command,generation,observed,failed,kept).unwrap();
            let g=job[1];
            match op{
                0=>break,
                1=>{
                    stream=None;
                    opening.store(true,SeqCst);
                    observed=current.load(SeqCst);
                }
                2=>{
                    let (owner,mut loss)=(tell.clone(),crate::k::NsLoss{generation:g,reported:false});
                    let lost=Box::new(move ||{
                        if crate::k::ns_loss(&mut loss).unwrap(){owner.tell(loss.generation,Told::Lost);}
                    });
                    let result=platform.start(make.take().unwrap(),lost);
                    opening.store(false,SeqCst);
                    failed=result.is_err();
                    if !failed{observed=current.load(SeqCst);}
                    started=Some(result);
                }
                3=>opening.store(false,SeqCst),
                4=>{
                    let opened=started.take().unwrap().map(|(s,f)|{stream=Some(s);f});
                    tell.tell(g,Told::Opened(opened));
                }
                5=>failed=platform.pause(stream.as_ref().unwrap(),on).is_err(),
                6=>{stream=None;tell.tell(g,Told::Lost);}
                7=>stream=None,
                _=>unreachable!()
            }
        }
    }
