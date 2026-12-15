impl CloudShadows{
    pub(crate) fn register(&mut self,r:&mut Registrar<'_>,light:&mut Option<PayloadId>,initial:&[u8;128]){
        let request=k::g3_cloud_register(light.is_some(),0).unwrap();
        r.look::<CloudShadow>();
        if request.serial&1!=0 {r.displayed_tick()}
        if request.serial&2!=0 {r.deadline()}
        if request.first!=0 {*light=Some(r.payload_record(initial))}
        let slot=r.payload_record(&encode(&CloudShadow::default()));
        let q=k::g3_cloud_register(true,slot.index()).unwrap();
        r.shader_part(q.op,&[q.generation,q.target]);
        self.slot=Some(slot);
    }
    #[cfg(not(exact_baked_shaders))]
    pub(crate) fn text(&self,text:&mut String){
        let slot=self.slot.expect("cloud shadow registered").index();
        let mut dst=vec![0;text.len()*3+8192];
        let mut work=vec![0;dst.len()];
        let n=k::g3_cloud_text(text.as_bytes(),slot,&mut dst,&mut work).unwrap();
        assert_ne!(n,u32::MAX,"lit_shade header");
        dst.truncate(n as usize);
        *text=String::from_utf8(dst).unwrap();
    }
    pub(crate) fn sync(&mut self,changes:&Changes<'_>,out:&mut Records<'_>){
        let mut changed=false;
        for (owner,value) in changes.of::<CloudShadow>(){
            let same=self.held.as_ref().is_some_and(|(o,_)|o==owner);
            match k::g3_cloud_sync(out.view().is_some(),value.is_some(),same).unwrap(){
                0=>continue,
                1=>self.held=Some((owner.clone(),*value.unwrap())),
                2=>self.held=None,
                _=>unreachable!()
            }
            changed=true;
        }
        if let (true,Some(slot))=(changed,self.slot) {
            let c=self.held.as_ref().map_or_else(CloudShadow::default,|(_,c)|*c);
            out.update_payload(slot,&encode(&c));
        }
    }
    pub(crate) fn until(&self)->Option<Tick>{
        let c=self.held.as_ref().map_or_else(CloudShadow::default,|(_,c)|*c);
        match k::g3_cloud_until(self.held.is_some(),&cloud(&c)).unwrap(){0=>None,t=>Some(Tick(t))}
    }
}
