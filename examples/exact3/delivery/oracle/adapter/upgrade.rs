    fn upgrade_trust(&self,mut trust:TrustState,boot:&BootRecord)->Result<TrustState>{
        let mut job=[0;2];
        let mut op=0;
        let mut error=None;
        let mut owner=false;
        let mut version=0;
        let mut root=None;
        loop{
            op=delivery_k::startup::del_upgrade(&mut job,op,error.is_some(),owner,
                trust.root_version,self.bootstrap.root_version,boot.root_floor,trust.time_floor,
                self.bootstrap.time_floor,boot.bootstrap_time_floor,version).unwrap();
            match op{
                4=>return Ok(trust),
                5=>return Err(Error::StaleTrust),
                6=>return Err(Error::StoreOwner),
                7=>return Err(Error::Trust(exact_trust::TrustError::VersionJump{expected:self.bootstrap.root_version,got:version})),
                8=>return Err(error.unwrap()),
                _=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>{
                        let (_,r)=exact_trust::parse_root(&self.bootstrap.root_bytes).map_err(Error::Trust)?;
                        owner=r.domain==trust.domain && r.channel==trust.channel;
                        version=r.version;
                        root=Some(r);
                    },
                    2=>{
                        let r=root.take().unwrap();
                        let known=trust.timestamp_floor_keys.is_some();
                        let mut keys=trust.timestamp_floor_keys.take().unwrap_or_default();
                        keys.extend(r.timestamp.keys.into_iter().map(|k|k.key_id));
                        let mut data=Vec::new();
                        let mut ends=Vec::new();
                        for key in &keys {
                            data.extend(key.as_bytes());
                            ends.push(data.len().try_into().unwrap());
                        }
                        let mut order=[0;32];
                        let n=delivery_k::startup::del_upgrade_keys(known,&data,&ends,&mut order).unwrap();
                        trust.timestamp_floor_keys=(n!=33).then(||order[..n as usize].iter()
                            .map(|&i|keys[i as usize].clone()).collect());
                        trust.root_version=version;
                        trust.root_bytes.clone_from(&self.bootstrap.root_bytes);
                    },
                    3=>{
                        trust.time_floor=job[1];
                        self.write_trust(&trust)?;
                    },
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
    }
