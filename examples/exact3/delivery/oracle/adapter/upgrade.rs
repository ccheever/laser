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
                        let prev=trust.timestamp_floor_keys.as_deref().unwrap_or_default().concat();
                        let keys=r.timestamp.keys.iter().map(|k|k.key_id.as_str()).collect::<String>();
                        let mut dst=[0;2048];
                        let n=delivery_k::trust::del_trust_epoch(prev.as_bytes(),keys.as_bytes(),
                            trust.timestamp_floor_keys.is_some(),true,true,trust.timestamp_seq_floor,&mut dst).unwrap();
                        trust.timestamp_floor_keys=(n!=255).then(||dst[..n as usize*64].chunks(64)
                            .map(|bytes|String::from_utf8(bytes.to_vec()).unwrap()).collect());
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

