    let mut q=k::ses_cli_open_host(1,1).unwrap();
    let mut before=vec![];
    let mut after=vec![];
    let mut cancelled=vec![];
    let mut opened=String::new();
    let mut url=Some(url);
    let mut error=None;
    while q.op!=17 {
        let answer=match q.op {
            11|14=>on(Record::Requests).map(Some),
            12=>exact_session_host::stage::write(dir,"first scene").map(|_|None).map_err(|e|internal(&e)),
            13=>on(Record::Open(url.take().unwrap())).map(Some),
            15=>on(Record::Cancelled).map(Some),
            16=>on(Record::Url).map(Some),
            _=>unreachable!(),
        };
        let mut status=0;
        match (q.op,answer) {
            (_,Err(d))=>{error=Some(d);status=1},
            (11,Ok(Some(Hosted::Requests(work))))=>before=work.into_iter().map(|w|w.capability.ticket).collect(),
            (12,Ok(None))=>{},
            (13,Ok(Some(Hosted::Opened(Err(r)))))=>{error=Some(unrouted(r));status=1},
            (13,Ok(_))=>{},
            (14,Ok(Some(Hosted::Requests(work))))=>after=work,
            (15,Ok(Some(Hosted::Cancelled(items))))=>cancelled=items,
            (16,Ok(Some(Hosted::Url(name))))=>opened=name,
            _=>status=2,
        }
        q=complete(&q,status);
    }
    let checkpoint=hosts.checkpoint(host);
    q=complete(&q,0);
    let result=match q.payload{
        0=>Ok((opened,after.iter().filter(|w|k::ses_cli_released(true,w.capability.ticket,&before).unwrap()).map(released).collect(),cancelled)),
        1=>Err(error.unwrap()),
        5=>Err(internal("no requests")),
        6=>Err(internal("no URL or cancellations")),
        _=>unreachable!()
    };
