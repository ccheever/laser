    pub fn stage_and_activate(&mut self,update:SignedUpdate<'_>,blobs:&BTreeMap<BlobDigest,Vec<u8>>,
        activate_now:impl FnOnce()->Option<u64>)->Result<ReleaseId>{
        let bytes=update.manifest;
        let now=update.now;
        let mut update=Some(update);
        let mut clock=Some(activate_now);
        let mut id=None;
        let mut declared=vec![];
        let mut supplied=vec![];
        let mut data=vec![];
        let mut missing=Vec::new();
        let mut op=0;
        let mut error=None;
        let mut j=[0;3];
        let mut found=false;
        let mut index=0;
        let mut n=0;
        loop {
            op=delivery_k::files::del_bundle(&mut j,op,error.is_some(),found,n).unwrap();
            match op {
                10=>return Ok(id.unwrap()),
                11=>return Err(Error::UnexpectedBlob),
                12=>return Err(Error::MissingBlobs),
                13=>return Err(error.unwrap()),
                _=>{}
            }
            let cursor=j[1] as usize;
            error=(||->Result<()>{
                match op{
                    1=>{require_clock(now)?;},
                    2=>id=Some(self.store.stage_update(update.take().unwrap(),self.schema_version)?),
                    3=>{
                        let m:BundleManifest=serde_json::from_slice(bytes)?;
                        for b in m.assets.values(){declared.extend(b.sha256);}
                        for (hash,v) in blobs{supplied.extend(*hash);data.push(v.as_slice());}
                        n=crate::packet::count32(data.len())?;
                    },
                    4=>{
                        let digest=&supplied[cursor*32..cursor*32+32];
                        found=delivery_k::files::del_lookup(&declared,digest).unwrap() as usize!=declared.len()/32;
                    },
                    5=>{
                        missing=self.store.missing_blobs_importing_embedded(id.unwrap())?;
                        n=crate::packet::count32(missing.len())?;
                    },
                    6=>{
                        index=delivery_k::files::del_lookup(&supplied,&missing[cursor].sha256).unwrap() as usize;
                        found=index!=data.len();
                    },
                    7=>self.store.stage_blob(id.unwrap(),missing[cursor].sha256,data[index])?,
                    9=>self.activate(id.unwrap(),clock.take().unwrap())?,
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
    }
