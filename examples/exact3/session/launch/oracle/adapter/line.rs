        let request=serde_json::from_str::<Request>(&line);
        let step=k::ses_launch_line(next,request.as_ref().map_or(0,|r|r.seq),request.is_ok(),
            matches!(&request,Ok(Request{op:Op::Close,..}))).unwrap();
        if step.action==4 { let _=std::hint::black_box(u64::MAX)+1; }
        next=step.next;
        let seq=step.seq;
        let op=match step.action {
            0|4=>Ok(request.unwrap().op),
            1=>Err((Code::Malformed,format!("not a request: {}",request.unwrap_err()))),
            2=>Err((Code::OutOfOrder,format!("request {seq} arrived where {next} was due"))),
            3=>{
                if let Some(paint)=paint {paint.barrier();}
                return close_connection(seq,out,lines.into_inner(),calls);
            }
            _=>unreachable!(),
        };
