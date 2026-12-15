    pub(crate) fn verify_recovery(&self,release:Release)->Result<record::Lock>{
        let mut dir=None;
        let mut lease=None;
        let mut manifest=None;
        let mut op=0;
        let mut error=None;
        let mut missing=false;
        loop {
            op=delivery_k::manifest::del_verify_recovery(op,error.is_some(),missing).unwrap();
            match op {
                7=>return Ok(lease.unwrap()),
                8=>return Err(error.unwrap()),
                9=>return Err(Error::MissingBlobs),
                _=>{}
            }
            error=(||->Result<()>{
                match op {
                    1=>dir=Some(self.release_directory(release.id.manifest_sha256)?),
                    2=>lease=Some(pin(dir.as_ref().unwrap())?),
                    3=>manifest=Some(Self::manifest_in(dir.as_ref().unwrap(),release.id.manifest_sha256,release.manifest_bytes)?),
                    4=>{
                        #[cfg(test)]
                        if let Some(hook)=&self.hooks.before_recovery_blobs{hook();}
                    },
                    5=>missing=!self.inspect_blobs(manifest.as_ref().unwrap())?.is_empty(),
                    6=>{
                        #[cfg(test)]
                        if let Some(hook)=&self.hooks.after_recovery_blobs{hook();}
                    },
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
    }

    fn check_migration(&self,boot:&BootRecord,candidate:Schema,current:u32)
        ->Result<Option<(Release,record::Lock)>>{
        let mut ranges=vec![];
        for schema in [candidate,boot.active.map_or(candidate,|r|r.schema),
                       boot.healthy.map_or(candidate,|r|r.schema),self.embedded]{
            ranges.extend([schema.min_read,schema.max_read,schema.writes]);
        }
        let available=8 | ((boot.active.is_some() as u32)<<1)
            | ((boot.healthy.is_some() as u32)<<2) | boot.stable as u32;
        let mut op=0;
        let mut result=None;
        loop {
            op=delivery_k::manifest::del_migrate(&ranges,available,current,self.envelope.min_schema_version,op,result.is_some()).unwrap();
            match op{
                1|2=>{
                    let r=[boot.active,boot.healthy][op as usize-1].unwrap();
                    result=self.verify_recovery(r).ok().map(|pin|(r,pin));
                },
                3=>return Ok(None),
                4=>return Ok(result),
                5=>return Err(Error::Schema("candidate must read current state and may not regress its schema")),
                6=>return Err(Error::Schema("install intact recovery that reads the current and migrated state")),
                _=>unreachable!()
            }
        }
    }

