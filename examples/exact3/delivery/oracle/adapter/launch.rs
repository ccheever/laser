    pub fn launch(config:HostConfig,prior:PriorTermination)->Result<Self>{
        let mut init=Some(config);
        let mut store=None;
        let mut launch=None;
        let mut generation=None;
        let mut schema_version=0;
        let mut attempt=None;
        let marker=CrashMarkerSlot::default();
        let mut op=0;
        let mut error=None;
        loop{
            op=delivery_k::handoff::del_launch_host(op,error.is_some(),attempt.is_some()).unwrap();
            match op{
                4=>return Ok(Self{store:store.unwrap(),launch:launch.unwrap(),generation,suspended:None,
                    marker,schema_version,first_pixel_ms:None,healthy:false}),
                5=>return Err(error.unwrap()),
                _=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>{
                        let c=init.take().unwrap();
                        let e=EmbeddedBundle{directory:c.embedded_dir,schema:c.embedded_schema,assets:Arc::new(c.embedded_assets)};
                        schema_version=c.schema_version;
                        let (s,l)=Delivery::open_and_begin_launch_with_termination(&c.store_root,c.envelope,
                            e,c.bootstrap.into_trust_state(),schema_version,prior)?;
                        attempt=l.boot_id;
                        store=Some(s);
                        launch=Some(l);
                    },
                    2=>generation=Some(store.as_mut().unwrap().open_generation(launch.as_ref().unwrap().active)?),
                    3=>marker.set(Some(store.as_ref().unwrap().crash_marker(attempt.unwrap())?)),
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
    }

