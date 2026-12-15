    fn check_reply_admitted_data(&self,cap:&Capability)->Result<(),Verdict>{
        let current=self.view.scene.session();
        let construction=exact_engine_api::Construction{
            session:cap.info.session,generation:cap.info.generation,stamp:cap.stamp,
        };
        let auth=self.reply_epoch.as_ref().map(|epoch|epoch.check_construction(current,&construction,|_|true));
        let state=self.session.as_ref().map_or(TicketState::Unknown,|s|s.work_state(cap.record));
        let verdict=ce_bindings::ce_check_reply_admitted(true,current,cap.info.session,self.session.is_some(),auth.is_some(),
            auth.and_then(Result::err).unwrap_or(Verdict::Accepted) as u32,state as u32,cap.info.owner,cap.info.ticket).unwrap();
        if ce_bindings::ce_accepts_reply(verdict).unwrap(){Ok(())}else{Err(Verdict::ALL[verdict as usize])}
    }
