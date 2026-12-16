    fn launch_input(mode:u32,json:&[u8],base:Option<&Path>,roots:Option<(PathBuf,PathBuf)>,
                    assets_json:&[u8],prior:PriorTermination)->Result<Self>{
        let mut roots=roots;
        let mut config:Option<HostConfig>=None;
        let mut assets:Option<BTreeMap<String,Blob>>=None;
        let mut bootstrap:Option<DeliveryBootstrap>=None;
        let mut session=None;
        let mut state=[0;4];
        let mut op=0;
        let mut error=None;
        loop {
            let b=bootstrap.as_ref();
            let minimum=b.and_then(|x|x.min_schema_version);
            op=delivery_k::startup::del_launch_input(&mut state,mode,op,error.is_some(),
                config.as_ref().is_some_and(|c|c.store_root.is_relative()),assets_json.len() as u64,
                b.map_or(0,|x|x.schema_version),minimum.unwrap_or_default(),minimum.is_some()).unwrap();
            match op{
                8=>return Ok(session.unwrap()),
                9=>return Err(error.unwrap()),
                _=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>config=Some(serde_json::from_slice(json)?),
                    2=>{
                        let c=config.as_mut().unwrap();
                        c.store_root=base.unwrap().join(&c.store_root);
                    },
                    3=>assets=Some(serde_json::from_slice(assets_json)?),
                    4=>assets=Some(serde_json::from_slice(b"{}")?),
                    5=>bootstrap=Some(DeliveryBootstrap::parse_for_launch(json)?.0),
                    6=>{
                        let (root,dir)=roots.take().unwrap();
                        let schema=Schema{min_read:state[1],max_read:state[2],writes:state[3]};
                        config=Some(bootstrap.take().unwrap().into_host_config(root,dir,schema,assets.take().unwrap()));
                    },
                    7=>session=Some(Self::launch(config.take().unwrap(),prior)?),
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
    }
