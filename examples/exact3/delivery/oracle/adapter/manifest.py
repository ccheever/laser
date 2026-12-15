def install_manifest(body,here,read,write):
    lib=body(read("lib"),"    pub fn reads(","delivery_k::manifest::del_reads(self.min_read,self.max_read,version).unwrap()")
    lib=lib[:lib.index("fn check_envelope(")]+(here/"envelope.rs").read_text().replace("pub fn","fn")+(here/"manifest.rs").read_text()+lib[lib.index("fn check_asset_path("):]
    write("lib",lib)
    s=read("store")
    s=s[:s.index("    pub(crate) fn verify_recovery(")]+(here/"migrate.rs").read_text()+s[s.index("    pub fn quarantined("):]
    s=body(s,"    fn accept_trust(",'''
        let mut floors=[boot.root_floor,boot.targets_floor];
        let mut op=0;
        let mut error=None;
        loop{
            op=delivery_k::manifest::del_accept(&mut floors,next.root_version,next.targets_seq_floor,op,before!=next,error.is_some()).unwrap();
            error=match op{
                1=>self.write_trust(next).err(),
                2=>{
                    boot.root_floor=floors[0];
                    boot.targets_floor=floors[1];
                    self.write_boot(boot).err()
                },
                3=>return Ok(()),4=>return Err(error.unwrap()),_=>unreachable!(),
            }
        }''')
    write("store",s)
    write("record",body(read("record"),"    pub(crate) fn same_recovery(",'''
        delivery_k::manifest::del_recovery(self.activation,before.activation,self.active==before.active,
            self.healthy==before.healthy,self.stable,before.stable).unwrap()'''))
    write("lib",body(read("lib"),"fn verify_manifest(",'''
    let mut op=0;
    let mut error=None;
    let mut manifest=None;
    loop{
        op=delivery_k::manifest::del_head(op,error.is_some(),bytes.len() as u64,targets.manifest_bytes,
            targets.target.as_bytes(),envelope.target.as_bytes()).unwrap();
        match op{
            4=>return Ok((ReleaseId{sequence:targets.sequence,manifest_sha256:targets.manifest_sha256},manifest.unwrap())),
            5=>return Err(Error::ManifestLength),
            6=>return Err(Error::Envelope(format!("signed target {:?}",targets.target))),
            7=>return Err(error.unwrap()),_=>{}
        }
        error=(||->Result<()>{
            match op{
                1=>manifest=Some(read_manifest(bytes,targets.manifest_sha256)?),
                2=>check_envelope(manifest.as_ref().unwrap(),envelope)?,
                3=>{blob_index(manifest.as_ref().unwrap().assets.entries())?;},
                _=>unreachable!()
            }
            Ok(())
        })().err();
    }'''))
