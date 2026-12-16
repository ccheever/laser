    pub fn stage_update(&mut self, update: SignedUpdate<'_>,schema_version: u32) -> Result<ReleaseId> {
        #[cfg(test)]
        let verifier=tests::ObservedVerifier(self.hooks.during_signature.as_deref());
        #[cfg(not(test))]
        let verifier=RingEd25519Verifier;
        let mut trust=None;
        let mut root=None;
        let mut prefix=None;
        let mut verified=None;
        let mut id=None;
        let mut manifest=None;
        let mut envelope=Vec::new();
        let mut digest=[0;32];
        let mut count=0;
        let mut existing=None;
        let mut _existing_pin=None;
        let mut index=Vec::<delivery_k::store::DelBlob>::new();
        let mut temp=None;
        let mut before=None;
        let mut _fallback=None;
        let mut lock=None;
        let mut boot=None;
        let mut parent=None;
        let mut releases=None;
        let mut header=[0;384];
        let mut header_len=0;
        let mut signed=Vec::new();
        let mut job=[0;6];
        let (mut op,mut a,mut b)=(0,0,0);
        let mut error=None;
        loop {
            op=delivery_k::store::del_stage(&mut job,&mut index,op,error.is_some(),a,b).unwrap();
            match op {
                100=>return Ok(id.unwrap()),
                101=>return Err(error.unwrap()),
                102=>return Err(Error::StaleRelease),
                103=>return Err(Error::StaleTrust),
                104=>return Err(Error::LaunchRecord),
                _=>{}
            }
            let cursor=job[3] as usize;
            a=0;
            b=0;
            let completion=(||->Result<()>{
                match op {
                    1=>lock=Some(self.transaction()?),
                    2=>boot=Some(self.boot_record()?),
                    3=>trust=Some(self.read_trust(boot.as_ref().unwrap())?),
                    4=>self.commit_initialization()?,
                    5|25=>drop(lock.take()),
                    6=>match verify_root_chain(trust.as_ref().unwrap(),update.now,update.root_chain,&verifier,Default::default()){
                        Ok(r)=>{a=r.rotated as u64;root=Some(r);}
                        Err(e)=>{prefix=e.rotated_root;a=prefix.is_some() as u64;return Err(Error::Trust(e.error));}
                    },
                    7=>self.accept_staging_trust(trust.as_ref().unwrap(),prefix.as_ref().unwrap())?,
                    8=>self.accept_staging_trust(trust.as_ref().unwrap(),&root.as_ref().unwrap().next_state)?,
                    9=>verified=Some(verify_release(root.as_ref().unwrap(),update.now,update.timestamp,update.targets,&verifier,Default::default()).map_err(Error::Trust)?),
                    10=>self.accept_staging_trust(&root.as_ref().unwrap().next_state,&verified.as_ref().unwrap().next_state)?,
                    11=>{
                        let (i,m)=verify_head(verified.as_ref().unwrap(),update.manifest,&self.envelope)?;
                        id=Some(i);
                        manifest=Some(m);
                    },
                    12=>{
                        envelope=compact_receipt(manifest.as_mut().unwrap())?;
                        delivery_k::transfer::trust_sha256_bytes(&envelope,&mut digest).unwrap();
                    },
                    13=>count=self.quarantine_count()?,
                    14=>self.check_quarantine(count,id.unwrap())?,
                    15=>{
                        existing=release(&self.root,id.unwrap().manifest_sha256)?;
                        a=existing.is_some() as u64;
                    },
                    16=>_existing_pin=Some(pin(existing.as_ref().unwrap())?),
                    17=>{Self::manifest_in(existing.as_ref().unwrap(),id.unwrap().manifest_sha256,verified.as_ref().unwrap().targets.manifest_bytes)?;}
                    18=>{self.compatibility_receipt(id.unwrap(),digest,envelope.len() as u64)?;}
                    19=>{
                        index=blob_index(manifest.as_ref().unwrap().assets.entries())?.into_values().map(Into::into).collect();
                    },
                    20=>{
                        let blob=Blob::from(index[cursor]);
                        if let Ok(Some(length))=recorded_length(existing.as_ref().unwrap(),&hex(blob.sha256)){
                            a=1;
                            b=length;
                        }
                    },
                    21=>temp=Some(Transfer::new(&self.root)?),
                    22=>{
                        let blob=Blob::from(index[cursor]);
                        write_new(&temp.as_ref().unwrap().dir,&hex(blob.sha256),&blob.bytes.to_le_bytes())?;
                    },
                    23=>temp=Some(prepare_release(&self.root,manifest.as_ref().unwrap(),update.manifest,&envelope)?),
                    24=>{
                        let (l,r,_)=self.lock_boot(Some(schema_version))?;
                        a=matches!(r.selection(),ActiveRelease::Staged(active) if same_release(active,id.unwrap())) as u64;
                        before=Some(r);
                        lock=Some(l);
                    },
                    26=>_fallback=self.check_migration(before.as_ref().unwrap(),manifest.as_ref().unwrap().schema,schema_version)?,
                    27=>{
                        let (l,r,_)=self.lock_boot(Some(schema_version))?;
                        lock=Some(l);
                        boot=Some(r);
                    },
                    28=>{
                        let r=boot.as_ref().unwrap();
                        a=(r.quarantine==count) as u64;
                        b=r.same_recovery(before.as_ref().unwrap()) as u64;
                    },
                    29=>a=(self.read_trust(boot.as_ref().unwrap())?==verified.as_ref().unwrap().next_state) as u64,
                    30=>{
                        a=boot.as_ref().unwrap().installed_stage;
                        b=self.read_stage_file()?.map_or(0,|(s,_)|s.epoch);
                    },
                    31=>{
                        let name=hex(Blob::from(index[cursor]).sha256);
                        temp.as_ref().unwrap().dir.rename(&name,existing.as_ref().unwrap(),&name)?;
                    },
                    32=>existing.as_ref().unwrap().sync()?,
                    33=>parent=Some(Directory::open(&self.root)?),
                    34=>releases=Some(parent.as_ref().unwrap().ensure("releases")?),
                    35=>a=releases.as_ref().unwrap().child(hex(id.unwrap().manifest_sha256))?.is_some() as u64,
                    36=>temp.as_ref().unwrap().dir.rename("release",releases.as_ref().unwrap(),hex(id.unwrap().manifest_sha256))?,
                    37=>releases.as_ref().unwrap().sync()?,
                    38=>parent.as_ref().unwrap().sync()?,
                    39=>{
                        drop(releases.take());
                        drop(parent.take());
                        let release=verified.as_ref().unwrap();
                        let id=id.unwrap();
                        header_len=delivery_k::store::del_stage_header(job[4],id.sequence,release.next_state.root_version,
                            release.targets.manifest_bytes,&id.manifest_sha256,
                            &self.trust_checkpoint(&release.next_state)?.digest,&mut header).unwrap() as usize;
                        let stamp=update.timestamp.unwrap_or_default();
                        let automated=matches!(release.root.freshness,FreshnessPolicy::Automated{..});
                        signed.resize(record::STAGE_BYTES,0);
                        let n=delivery_k::store::del_signed_stage(automated,update.timestamp.is_some(),
                            stamp,update.targets,&mut signed).unwrap();
                        if n==0 || header_len==0 {return Err(Error::LaunchRecord);}
                        signed.truncate(n as usize);
                    },
                    40=>record::write_checkpoint(&self.root.join("stage.json"),&header[..header_len],&signed)?,
                    _=>panic!("invalid staging request {op}"),
                }
                Ok(())
            })();
            if let Err(e)=completion {error=Some(e);}
        }
    }
