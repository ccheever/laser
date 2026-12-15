impl RemoteRegion {
    fn stream_op(&mut self,op:u32,id:u64,epoch:u64)->Result<bool,WireError>{
        let mut s=[self.active_stream_id,self.active_stream_gen,self.closed_stream_gen,
            self.rejected_stream_gen.is_some() as u64,self.rejected_stream_gen.unwrap_or_default(),
            self.pending_push_epoch,self.pending_cold_sync.is_some() as u64,
            self.pending_cold_sync.as_ref().map_or(0,|p|p.stream_id),0];
        let rc=crate::k::sh_stream(op,id,epoch,&mut s).unwrap();
        if rc==17{return Ok(false)}
        crate::bridge::error(rc)?;
        self.active_stream_id=s[0];
        self.active_stream_gen=s[1];
        self.closed_stream_gen=s[2];
        self.rejected_stream_gen=(s[3]!=0).then_some(s[4]);
        self.pending_push_epoch=s[5];
        if s[6]==0 {self.pending_cold_sync=None;}
        if s[8]!=0 {self.push_decoder.reset();}
        Ok(true)
    }
    fn dispatch(&self,index:usize)->Result<DispatchedServerAction,WireError>{
        let item=self.nodes.get(index).and_then(|n|match &n.action {
            NodeAction::ServerAction{action_name,envelope_digest}=>Some((action_name,*envelope_digest)),
            _=>None
        });
        let mut bytes=vec![];
        let names:Vec<_>=self.allowed_actions.iter().map(|name|crate::bridge::put(&mut bytes,name.as_bytes())).collect();
        let (name,digest)=item.map_or(("",0),|(n,d)|(n.as_str(),d));
        crate::bridge::error(crate::k::sh_dispatch(item.is_some(),digest,self.local_envelope_digest,name.as_bytes(),&bytes,&names).unwrap())?;
        Ok(DispatchedServerAction{action_name:name.to_owned(),envelope_digest:digest})
    }
}
