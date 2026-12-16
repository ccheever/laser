        let mut replies = self.device.poll();
        let waiting=self.presented.is_some_and(|(id,_)|self.device.awaits_present_fault(id));
        match gn::gn_pending(waiting,!self.pending.is_empty()).unwrap(){
            1=>{self.pending.append(&mut replies);return replies;}
            2=>{self.pending.append(&mut replies);std::mem::swap(&mut self.pending,&mut replies);}
            _=>{}
        }
        let mut tags=replies.iter().map(|r|match &r.body{
            ReplyBody::DeviceLost{..}=>1,
            _ if Some(r.submission)!=self.presented.map(|p|p.0)=>0,
            ReplyBody::Committed=>2,
            ReplyBody::PresentSkipped{surface} if *surface==SURFACE=>3,
            ReplyBody::Fault{reason,..} if gn::gn_surface_fault(reason.as_bytes()).unwrap()=>4,
            _=>0
        }).collect::<Vec<u8>>();
        let prefix=gn::gn_device_prefix(&tags).unwrap() as usize;
        if prefix!=0{
            device_first(&mut replies[..prefix]);
            if let Some((_,outcome))=&mut self.presented{*outcome=Presented::Device;}
        }else if let Some((_,outcome))=&mut self.presented{
            match gn::gn_poll_surface(&mut tags,self.device.surface_lost(SURFACE),*outcome==Presented::Shown).unwrap(){
                1=>self.loss=None,
                2=>*outcome=Presented::Again,
                3=>*outcome=Presented::Lost,
                _=>{}
            }
            let mut keep=tags.into_iter();
            replies.retain(|_|keep.next().unwrap()!=5);
        }
        replies
