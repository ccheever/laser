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
                        matched=id.is_some_and(|wanted|same_release(item.release,wanted));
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
    s=body(read("store"),"    fn accept_staging_trust(",'''
        let mut guard=None;
        let mut boot=None;
        let mut same=false;
        let mut op=0;
        let mut error=None;
        loop {
            op=delivery_k::store::del_commit_trust(op,error.is_some(),same).unwrap();
            match op{
                5=>return Ok(()),6=>return Err(Error::StaleTrust),7=>return Err(error.unwrap()),_=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>guard=Some(self.transaction()?),
                    2=>boot=Some(self.boot_record()?),
                    3=>same=self.read_trust(boot.as_ref().unwrap())?==*before,
                    4=>self.accept_trust(boot.as_mut().unwrap(),before,next)?,
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }''')
    s=body(s,"    fn read_stage_for(",'''
        let stage=self.read_stage_file()?;
        let epoch=stage.as_ref().map_or(0,|(s,_)|s.epoch);
        Ok(if delivery_k::store::del_stage_visible(stage.is_some(),epoch,boot.installed_stage).unwrap(){stage}else{None})''')
    s=body(s,"    fn blob_present(",'''
        let mut file=None;
        let mut op=0;
        let mut status=0;
        let mut error=None;
        loop{
            op=delivery_k::store::del_presence(op,status).unwrap();
            match op{
                1=>match open_blob(&self.root,blob.sha256){
                    Ok(f)=>{file=f;status=file.is_none() as u32;}
                    Err(e)=>{error=Some(e);status=2;}
                },
                2=>match verify_blob(file.take().unwrap(),blob){
                    Ok(())=>status=0,
                    Err(Error::BlobDigest|Error::BlobLength)=>status=1,
                    Err(e)=>{error=Some(e);status=2;}
                },
                3=>return Ok(true),4=>return Ok(false),5=>return Err(error.unwrap()),
                _=>unreachable!()
            }
        }''')
    s=body(s,"    pub(crate) fn launch_selection(",'''
        let embedded=matches!(binary,BinarySelection::EmbeddedOnly);
        if delivery_k::record::del_record_selection(boot.active.is_some(),embedded).unwrap(){
            ActiveRelease::Staged(boot.active.unwrap().id)
        }else{ActiveRelease::Embedded}''')
    for sig,kind in [("    fn manifest_in(","false"),("    fn compatibility_receipt(","true")]:
        a=s.index(".map_err(|error| match error {",s.index(sig))
        b=s.index("})?;",a)
        s=s[:a]+""".map_err(|error|{
            let code=match &error{Error::BlobLength=>1,Error::BlobDigest=>2,_=>3};
            match delivery_k::store::del_receipt_error("""+kind+""",code).unwrap(){
                1=>Error::ManifestLength,2=>Error::ManifestDigest,4=>Error::CompatibilityReceipt,_=>error
            }
        """+s[b:]
    write("store",s)
