def install_startup(body,here,read,write):
    s=read("store")
    for start,end,fragment in [("    fn open_locked(","    fn embedded_boot(","open"),
                               ("    pub(crate) fn check_binary(","    fn boot_record(","binary"),
                               ("    fn upgrade_trust(","    fn stored_trust(","upgrade")]:
        s=s[:s.index(start)]+(here/(fragment+".rs")).read_text()+s[s.index(end):]
    s=s[:s.index("                let name = entry\n")]+"""                let name = entry.file_name().unwrap().as_encoded_bytes();
                let reserved = delivery_k::startup::del_reserved(name,false).unwrap();
"""+s[s.index("                reserved && same_file"):]
    s=s[:s.index('            if name == "lock"')]+"""            if delivery_k::startup::del_reserved(name.as_encoded_bytes(),true).unwrap() {
"""+s[s.index("                continue;",s.index('            if name == "lock"')):]
    write("store",s)
    write("lib",body(read("lib"),"    fn parse_checked(",'''
        let mut op=0;
        let mut error=None;
        let mut config=None;
        let mut root=None;
        let mut valid=false;
        let mut domain=false;
        let mut channel=false;
        let mut version=0;
        let mut expected=0;
        let mut at=now_secs.filter(|&t|t!=0);
        loop {
            op=delivery_k::startup::del_bootstrap(op,error.is_some(),bytes.len() as u64,
                now_secs.is_some(),valid,domain,channel,version,expected).unwrap();
            match op{
                6=>return Ok((config.unwrap(),root.unwrap())),
                7=>return Err(Error::Bootstrap(format!("delivery.json ({} bytes) exceeds {BOOTSTRAP_LIMIT} bytes",bytes.len()))),
                8=>return Err(Error::Bootstrap("origin must be an HTTPS URL (or literal loopback HTTP for local testing) without credentials, query, or fragment".into())),
                9=>return Err(Error::Bootstrap("domain, channel, or root_version disagrees with signed root_text".into())),
                10=>return Err(error.unwrap()),
                _=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>config=Some(serde_json::from_slice::<Self>(bytes)?),
                    2=>valid=validate_origin_url(&config.as_ref().unwrap().origin),
                    3=>at=Some(exact_trust::parse_root(config.as_ref().unwrap().root_text.as_bytes()).map_err(Error::Trust)?.1.issued_at),
                    4=>{
                        let cfg=config.as_ref().unwrap();
                        let r=exact_trust::verify_root_self_signature(cfg.root_text.as_bytes(),at,
                            &exact_trust::RingEd25519Verifier,exact_trust::VerifierPolicy::default()).map_err(Error::Trust)?;
                        domain=r.domain==cfg.domain;
                        channel=r.channel==cfg.channel;
                        version=r.version;
                        expected=cfg.root_version;
                        root=Some(r);
                    },
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }'''))
    s=read("lib")
    a=s.index("        host::HostConfig {",s.index("    pub fn into_host_config("))
    b=s.index("                min_schema_version:",a)
    s=s[:a]+"""
        let mut fields=[0;3];
        let mut id=Vec::new();
        let mut bytes=[0u8;4097];
        let mut part=&[][..];
        let mut op=0;
        loop {
            let n=part.len().min(bytes.len()-1);
            let next=delivery_k::startup::del_host_config(&mut fields,self.schema_version,
                self.min_schema_version.unwrap_or_default(),self.min_schema_version.is_some(),
                self.embedded_bundle_id.is_some(),op,n==part.len(),&part[..n],&mut bytes).unwrap();
            id.extend_from_slice(&bytes[..fields[2] as usize]);
            part=match next {
                4=>break,
                same if same==op=>&part[n..],
                1=>self.embedded_bundle_id.as_ref().unwrap().as_bytes(),
                2=>self.domain.as_bytes(),
                3=>self.channel.as_bytes(),
                _=>unreachable!(),
            };
            op=next;
        }
"""+s[a:b]+"""                min_schema_version: fields[1],
                embedded_bundle_id: String::from_utf8(id).unwrap(),
"""+s[s.index("                plan_format_contract: None,",b):]
    write("lib",s)
