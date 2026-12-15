        if let Err(verdict)=self.admit_served(capability) {return verdict}
        let served=self.served.as_mut().expect("admitted");
        k::eo_source(&mut served.flight,6,0,false).unwrap();
        let http=matches!(reply,Reply::Response{..}|Reply::Failed{..});
        let paged=served.paging.is_some();
        let first=k::eo_delivery(0,http,paged,false).unwrap();
        let (answer,phase)=match first {
            1=>{
                let message=format!("{}: an answer that is not an HTTP reply",served.source);
                (OriginAnswer::Served(Err(refusal(FailureCode::Error.name(),&message,""))),first)
            }
            2|3=>{
                let decode=match first {
                    2=>Served::rows,
                    _=>served.paging.as_ref().unwrap().links.reply,
                };
                let rows=decode(served,reply);
                let phase=k::eo_delivery(first,http,paged,rows.is_ok()).unwrap();
                let answer=match phase {
                    4=>{
                        k::eo_source(&mut served.flight,7,0,false).unwrap();
                        served.rows=Some(rows.ok().unwrap());
                        OriginAnswer::Sourced
                    },
                    5=>OriginAnswer::Served(Err(rows.unwrap_err())),
                    _=>unreachable!(),
                };
                (answer,phase)
            }
            _=>unreachable!(),
        };
        let verdict=self.deliver_origin(capability.ticket,answer);
        match k::eo_delivery(phase,http,paged,true).unwrap(){
            6=>verdict,7=>Verdict::ReplyRefused,_=>unreachable!(),
        }
