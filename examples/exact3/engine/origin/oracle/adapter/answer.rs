        let (epoch,counter)=answered_op.map_or((0,0),|op|(op.epoch,op.counter));
        let ticket=k::eo_local(capability.ticket).unwrap();
        let kind=capability.kind;
        let code=k::eo_admit(self.door.page(capability.ticket),ticket,capability.owner,kind as u32+1,
            reply.kind() as u32+1,answered_op.is_some(),epoch,counter).unwrap();
        if code!=0 { return Door::verdict(code) }
        let read=k::eo_read(self.door.page(capability.ticket),ticket).unwrap();
        let old=kind==CollectionKind::Read && self.state().is_some_and(|s|s.superseded(read));
        let answer=if old { None } else { self.answer(reply,read).ok() };
        let fits=answer.as_ref().is_some_and(|a| self.state().is_none_or(|s|s.fits(a).is_ok()));
        let code=k::eo_settle(&mut self.door.log[k::eo_ticket_page(capability.ticket).unwrap() as usize],ticket,old,fits).unwrap();
        if code!=0 {return Door::verdict(code)}
        let answer=answer.unwrap();
