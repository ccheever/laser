    fn open_locked(root:&Path,envelope:BinaryEnvelope,embedded:EmbeddedBundle,bootstrap:TrustState)
        ->Result<(Self,record::Lock,BootRecord)>{
        let schema=embedded.schema;
        let floor=envelope.min_schema_version;
        let root_version=bootstrap.root_version;
        let time=bootstrap.time_floor;
        let mut init=Some((envelope,embedded,bootstrap));
        let mut owner=[0;32];
        let mut binary=[0;32];
        let mut path=None;
        let mut store=None;
        let mut lock=None;
        let mut boot=None;
        let mut trust=None;
        let mut job=[0;3];
        let (mut op,mut x,mut y)=(0,0,0);
        let mut error=None;
        loop {
            op=delivery_k::startup::del_open(&mut job,op,error.is_some(),boot.is_some(),schema.min_read,schema.max_read,
                    schema.writes,floor,root_version,time,x,y).unwrap();
            match op{
                18=>return Ok((store.unwrap(),lock.unwrap(),boot.unwrap())),
                19=>return Err(error.unwrap()),
                20=>return Err(Error::Schema("embedded receipt must cover the binary schema and its writes")),
                _=>{}
            }
            x=0;
            y=0;
            error=(||->Result<()>{
                match op{
                    1=>{
                        let b=&init.as_ref().unwrap().2;
                        owner=sha256_bytes(&serde_json::to_vec(&(&b.domain,&b.channel))?);
                    },
                    2=>binary=sha256_bytes(&serde_json::to_vec(&(&init.as_ref().unwrap().0,root_version))?),
                    3=>fs::create_dir_all(root)?,
                    4=>path=Some(root.canonicalize()?),
                    5=>{
                        let (envelope,embedded,bootstrap)=init.take().unwrap();
                        store=Some(Self{
                            root:path.take().unwrap(),owner,binary,envelope,embedded:schema,
                            embedded_assets:embedded.assets,embedded_directory:embedded.directory.canonicalize()?,
                            bootstrap,launch_owner:None,
                            #[cfg(test)]
                            hooks:tests::Hooks::default(),
                        });
                    },
                    _=>{
                        let s=store.as_ref().unwrap();
                        match op{
                            6=>s.check_embedded_path()?,
                            7=>lock=Some(s.transaction()?),
                            8=>{
                                boot=record::read_boot(&s.root,owner)?;
                                if let Some(b)=&boot{x=b.root_floor;y=b.bootstrap_time_floor;}
                            },
                            9|14=>{
                                trust=s.stored_trust()?;
                                x=trust.is_some() as u64;
                                y=(trust.as_ref()==Some(&s.bootstrap)) as u64;
                            },
                            10=>x=s.upgrade_trust(trust.take().unwrap(),boot.as_ref().unwrap())?.root_version,
                            11=>{
                                let b=boot.as_mut().unwrap();
                                b.root_floor=job[1];b.bootstrap_time_floor=job[2];
                                s.write_boot(b)?;
                            },
                            12=>boot=Some(s.embedded_boot()),
                            13=>x=s.can_bootstrap()? as u64,
                            15=>s.write_trust(&s.bootstrap)?,
                            16=>s.write_boot(boot.as_ref().unwrap())?,
                            17=>s.commit_initialization()?,
                            _=>unreachable!()
                        }
                    }
                }
                Ok(())
            })().err();
        }
    }

