    pub fn activate_at(&mut self,id:ReleaseId,schema_version:u32,now:impl FnOnce()->Option<u64>)->Result<()> {
        let mut clock=Some(now);
        let mut sample=None;
        let mut count=0;
        let mut before=None;
        let mut candidate=None;
        let mut directory=None;
        let mut _pin=None;
        let mut manifest=None;
        let mut envelope=Vec::new();
        let mut digest=[0;32];
        let mut fallback=None;
        let mut boot=None;
        let mut lock=None;
        let mut blob_parent=None;
        let mut blobs=None;
        let mut trust=None;
        let mut root=None;
        let mut verified=None;
        let mut job=[0;6];
        let (mut op,mut a,mut b)=(0,0,0);
        let mut error=None;
        loop {
            op=delivery_k::store::del_activate(&mut job,op,error.is_some(),a,b).unwrap();
            match op {
                100=>return Ok(()),
                101=>return Err(error.unwrap()),
                102=>return Err(Error::StaleRelease),
                103=>return Err(Error::StaleTrust),
                105=>return Err(Error::MissingBlobs),
                _=>{}
            }
            a=0;
            b=0;
            let completion=(||->Result<()>{
                match op {
                    1=>count=self.quarantine_count()?,
                    2=>self.check_quarantine(count,id)?,
                    3=>{
                        let (l,r,_)=self.lock_boot(Some(schema_version))?;
                        a=(r.quarantine==count) as u64;
                        b=matches!(r.selection(),ActiveRelease::Staged(active) if same_release(active,id)) as u64;
                        before=Some(r);
                        lock=Some(l);
                    },
                    4=>{
                        candidate=self.read_stage_for(before.as_ref().unwrap())?;
                        a=candidate.as_ref().is_some_and(|(s,_)|same_release(s.id,id)) as u64;
                        drop(lock.take());
                    },
                    5=>directory=Some(self.release_directory(id.manifest_sha256)?),
                    6=>_pin=Some(pin(directory.as_ref().unwrap())?),
                    7=>manifest=Some(Self::manifest_in(directory.as_ref().unwrap(),id.manifest_sha256,candidate.as_ref().unwrap().0.manifest_bytes)?),
                    8=>check_envelope(manifest.as_ref().unwrap(),&self.envelope)?,
                    9=>{
                        envelope=compact_receipt(manifest.as_mut().unwrap())?;
                        delivery_k::transfer::trust_sha256_bytes(&envelope,&mut digest).unwrap();
                    },
                    10=>{self.compatibility_receipt(id,digest,envelope.len() as u64)?;}
                    11=>a=self.inspect_blobs(manifest.as_ref().unwrap())?.len() as u64,
                    12=>fallback=self.check_migration(before.as_ref().unwrap(),manifest.as_ref().unwrap().schema,schema_version)?,
                    13=>{
                        let (l,r,_)=self.lock_boot(Some(schema_version))?;
                        boot=Some(r);
                        lock=Some(l);
                    },
                    14=>{
                        let r=boot.as_ref().unwrap();
                        a=(r.quarantine==count) as u64;
                        b=r.same_recovery(before.as_ref().unwrap()) as u64;
                    },
                    15=>a=(self.read_stage_for(boot.as_ref().unwrap())?==candidate) as u64,
                    16=>{
                        trust=Some(self.read_trust(boot.as_ref().unwrap())?);
                        a=trust.as_ref().unwrap().root_version;
                        b=candidate.as_ref().unwrap().0.root_version;
                    },
                    17=>{
                        blob_parent=Some(Directory::open(&self.root)?);
                        blobs=blob_parent.as_ref().unwrap().child("blobs")?;
                        a=blobs.is_some() as u64;
                    },
                    18=>blobs.take().unwrap().sync()?,
                    19=>{drop(blob_parent.take());sample=clock.take().unwrap()();},
                    20=>root=Some(verify_root_chain(trust.as_ref().unwrap(),sample,&[],&RingEd25519Verifier,Default::default()).map_err(|e|Error::Trust(e.error))?),
                    21=>{
                        let signed=&candidate.as_ref().unwrap().1;
                        let v=verify_release(root.as_ref().unwrap(),sample,signed.timestamp.as_deref(),&signed.targets,&RingEd25519Verifier,Default::default()).map_err(Error::Trust)?;
                        a=(&v.next_state==trust.as_ref().unwrap()) as u64;
                        verified=Some(v);
                    },
                    22=>self.accept_trust(boot.as_mut().unwrap(),trust.as_ref().unwrap(),&verified.as_ref().unwrap().next_state)?,
                    23=>{
                        let t=&verified.as_ref().unwrap().targets;
                        a=same_release(ReleaseId{sequence:t.sequence,manifest_sha256:t.manifest_sha256},id) as u64;
                        b=(t.manifest_bytes==candidate.as_ref().unwrap().0.manifest_bytes) as u64;
                    },
                    24=>{
                        let r=boot.as_mut().unwrap();
                        r.healthy=fallback.as_ref().map(|(release,_)|*release);
                        r.active=Some(Release{id,schema:manifest.as_ref().unwrap().schema,envelope_sha256:digest,
                            envelope_bytes:envelope.len() as u64,manifest_bytes:candidate.as_ref().unwrap().0.manifest_bytes});
                        r.stable=false;
                        r.next_activation()?;
                    },
                    25=>boot.as_mut().unwrap().installed_stage=candidate.as_ref().unwrap().0.epoch,
                    26=>self.write_boot(boot.as_ref().unwrap())?,
                    _=>panic!("invalid activation request {op}"),
                }
                Ok(())
            })();
            error=completion.err();
        }
    }
