    pub fn stage_blob(&mut self,id:ReleaseId,digest:BlobDigest,input:impl Read)->Result<()> {
        let mut checkpoint=None;
        let mut release=None;
        let mut blob=None;
        let mut stream=Some(input);
        let mut temp=None;
        let mut _lock=None;
        let mut boot=None;
        let mut j=[0;2];
        let mut error=None;
        let (mut op,mut value)=(0,false);
        loop {
            op=delivery_k::assets::del_stage_blob(&mut j,op,error.is_some(),value).unwrap();
            match op {
                12=>return Ok(()),
                13=>return Err(Error::UnexpectedBlob),
                14=>return Err(Error::StaleRelease),
                15=>return Err(Error::StaleTrust),
                16=>return Err(error.unwrap()),
                _=>{}
            }
            value=false;
            error=(||->Result<()>{
                match op {
                    1=>{let (s,sf,t,tf)=self.blob_checkpoint(id)?;checkpoint=Some((s,tf,t,sf));},
                    2=>release=Some(self.release_directory(id.manifest_sha256)?),
                    3=>{
                        blob=recorded_length(release.as_ref().unwrap(),&hex(digest))?.map(|bytes|Blob{bytes,sha256:digest});
                        value=blob.is_some();
                    },
                    4=>temp=Some(prepare_blob(&self.root,blob.unwrap(),stream.take().unwrap())?),
                    5=>value=self.blob_present(blob.unwrap())?,
                    6=>_lock=Some(self.transaction()?),
                    7=>{
                        let r=self.boot_record()?;
                        value=r.installed_stage!=checkpoint.as_ref().unwrap().0.epoch;
                        boot=Some(r);
                    },
                    8=>value=checkpoint.as_ref().unwrap().3.is_current(&self.root.join("stage.json"))?,
                    9=>value=checkpoint.as_ref().unwrap().1.is_current(&self.root.join("trust.json"))?,
                    10=>{
                        let (s,_,t,_)=checkpoint.as_ref().unwrap();
                        self.check_stage_trust(boot.as_ref().unwrap(),t,s)?;
                    },
                    11=>publish_blob(&self.root,blob.unwrap(),temp.as_ref().unwrap())?,
                    _=>unreachable!(),
                }
                Ok(())
            })().err();
        }
    }
