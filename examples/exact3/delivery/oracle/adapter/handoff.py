def install_handoff(body,here,read,write):
    s=read("store")
    for start,end,fragment in [("    pub fn import_embedded_blob(","    pub fn activate(","import"),
                               ("    fn inspect_blobs(","    fn blob_present(","inspect"),
                               ("    fn blob_checkpoint(","    fn check_stage_trust(","checkpoint")]:
        s=s[:s.index(start)]+(here/(fragment+".rs")).read_text()+s[s.index(end):]
    s=body(s,"    pub(crate) fn missing_blobs_importing_embedded(",'''
        let missing=self.missing_blobs(id)?;
        let embedded=Generation::embedded(self.embedded_assets.clone(),self.embedded_directory.clone());
        Ok(missing.into_iter().filter(|b|!self.reuse(&embedded,*b)).collect())''')
    s=body(s,"    pub fn quarantined(","self.scan_quarantine(self.quarantine_count()?,None)")
    s=body(s,"    fn check_quarantine(","self.scan_quarantine(count,Some(id)).map(|_|())")
    s=body(s,"    fn read_trust(",'''
        let t=self.stored_trust()?.ok_or(Error::MissingTrust)?;
        let result=delivery_k::handoff::del_store_trust(2,false,true,true,true,true,
            t.targets_seq_floor,boot.targets_floor,boot.active.map_or(0,|r|r.id.sequence)).unwrap();
        match result{4=>self.upgrade_trust(t,boot),7=>Err(Error::StaleTrust),_=>unreachable!()}''')
    s=body(s,"    fn stored_trust(",'''
        let mut stored=None;
        let mut op=0;
        let mut error=None;
        let (mut domain,mut channel,mut same)=(false,false,false);
        loop{
            op=delivery_k::handoff::del_store_trust(op,error.is_some(),stored.is_some(),domain,channel,same,0,0,0).unwrap();
            match op{
                4=>return Ok(stored.map(|(_,TrustRecord(t))|t)),
                5=>return Ok(None),
                6=>return Err(Error::StoreOwner),
                7=>return Err(Error::StaleTrust),
                8=>return Err(error.unwrap()),_=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>{
                        stored=record::read_bounded::<(TrustCheckpoint,TrustRecord)>(&self.root.join("trust.json"),record::TRUST_BYTES)?;
                        if let Some((_,TrustRecord(t)))=&stored{
                            domain=t.domain==self.bootstrap.domain;
                            channel=t.channel==self.bootstrap.channel;
                        }
                    },
                    2=>{
                        let (checkpoint,TrustRecord(t))=stored.as_ref().unwrap();
                        same=*checkpoint==self.trust_checkpoint(t)?;
                    },
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }''')
    s+="""
impl Delivery{
    fn scan_quarantine(&self,count:u64,id:Option<ReleaseId>)->Result<Vec<QuarantinedRelease>>{
        let mut index=[0];
        let mut error=None;
        let mut matched=false;
        let mut out=vec![];
        loop{
            match delivery_k::handoff::del_quarantine(&mut index,count,error.is_some(),matched).unwrap(){
                1=>match self.read_quarantine(index[0]){
                    Ok(item)=>{
                        matched=id==Some(item.release);
                        if id.is_none(){out.push(item);}
                    },
                    Err(e)=>error=Some(e)
                },
                2=>return Ok(out),3=>return Err(Error::Quarantined),4=>return Err(error.unwrap()),_=>unreachable!()
            }
        }
    }
}
"""
    write("store",s)
    h=read("host")
    h=h[:h.index("    pub fn launch(")]+(here/"launch.rs").read_text()+h[h.index("    pub fn launch_json("):]
    write("host",body(h,"    pub fn stage_metadata_reply_json(",'''
        let (id,missing)=self.stage_metadata_json(metadata_json,now_secs)?;
        let mut hashes=id.manifest_sha256.to_vec();
        let mut sizes=Vec::new();
        let mut bytes=vec![0;192+128*missing.len()];
        for b in missing{hashes.extend(b.sha256);sizes.push(b.bytes);}
        let n=delivery_k::handoff::del_missing_json(id.sequence,&hashes,&sizes,&mut bytes).unwrap();
        assert_ne!(n,0);
        bytes.truncate(n as usize);
        Ok(String::from_utf8(bytes).unwrap())'''))
