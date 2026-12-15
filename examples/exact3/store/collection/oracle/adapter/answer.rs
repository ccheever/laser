        let prepared=self.fence(prepared);
        let tag=match &prepared {Err(_)=>0,Ok(Prepared::Repeated(_))=>1,Ok(Prepared::Commit(..))=>2};
        let (batch,ack,jobs,tickets)=match (k::col_engine_answer(tag,0,false).unwrap(),prepared) {
            (1,Err(error))=>return ApplyReply::Refused(error),
            (2,Ok(Prepared::Repeated(head)))=>return ApplyReply::Repeated(head),
            (3,Ok(Prepared::Commit(batch,ack,jobs,tickets)))=>(batch,ack,jobs,tickets),
            _=>unreachable!(),
        };
        let durability=store_mode(k::col_engine_publish(0,0,input.durability==Durability::Strict,false).unwrap());
        let result=self.commit_marks(&batch,durability,jobs,tickets);
        let mut done=3;
        loop {
            done=k::col_engine_answer(tag,done,result.is_err()).unwrap();
            match done {
                1=>return ApplyReply::Refused(result.unwrap_err()),
                4=>self.view_notice(ViewNotice::Commit(input,&batch,ack.seq)),
                5=>return ApplyReply::Accepted(ack),
                _=>unreachable!(),
            }
        }
