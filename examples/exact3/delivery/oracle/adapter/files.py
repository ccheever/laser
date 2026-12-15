def install_files(body,here,read,write):
    r=read("record")
    r=r[:r.index("pub(crate) fn read_bounded<")]+(here/"document.rs").read_text()+r[r.index("pub(crate) fn open("):]
    r=body(r,"pub(crate) fn read_boot(",'''
    Ok(document::<BootRecord>(3,&root.join("record.json"),BOOT_BYTES,None,Some(owner),|b|{
        b.targets_floor=b.targets_floor();
        b.owner
    })?.decoded)''')
    write("record",r)
    a=read("assets")
    a=a[:a.index("pub(crate) fn prepare_release(")]+(here/"prepare.rs").read_text()+a[a.index("pub(crate) fn read_receipt("):]
    a=body(a,"    fn drop(",'''
        let _=perform(3,|op|match op{
            1=>self.dir.clear(),
            2=>Ok(self.parent.remove_empty(self.name.as_ref())?),
            _=>unreachable!()
        });''')
    write("assets",a)
    s=read("store")
    s=s[:s.index("    pub fn open_generation(")]+(here/"generation.rs").read_text()+s[s.index("    pub(crate) fn missing_blobs_importing_embedded("):]
    s=body(s,"    pub fn missing_blobs(",'''
        let mut stage=None;
        let mut manifest=None;
        let mut missing=None;
        let mut error=None;
        let mut op=0;
        let mut same=false;
        loop{
            op=delivery_k::files::del_missing(op,error.is_some(),same).unwrap();
            match op{
                5=>return Ok(missing.unwrap()),6=>return Err(error.unwrap()),
                7=>return Err(Error::StaleRelease),_=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>stage=Some(self.blob_checkpoint(id)?.0),
                    2=>manifest=Some(self.manifest(id.manifest_sha256,stage.as_ref().unwrap().manifest_bytes)?),
                    3=>missing=Some(self.inspect_blobs(manifest.as_ref().unwrap())?),
                    4=>same=self.blob_checkpoint(id)?.0==*stage.as_ref().unwrap(),
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }''')
    write("store",s)
    h=read("host")
    h=h[:h.index("    pub fn stage_and_activate(")]+(here/"bundle.rs").read_text()+h[h.index("    pub fn stage_and_activate_json("):]
    write("host",h)
    r=body(read("record"),"pub(crate) fn try_lock(",'''
    let result=take(&file,shared);
    let status=match result{Ok(true)=>0,Ok(false)=>1,Err(_)=>2};
    match delivery_k::files::del_lease(false,status).unwrap(){
        1=>Ok(Some(Lock(file))),2=>Ok(None),4=>Err(result.unwrap_err().into()),_=>unreachable!()
    }''')
    r=body(r,"pub(crate) fn transaction(",'''
    let lock=try_lock(lock_file(&root.join("lock"))?,false)?;
    match delivery_k::files::del_lease(true,u32::from(lock.is_none())).unwrap(){
        1=>Ok(lock.unwrap()),3=>Err(io::Error::from(io::ErrorKind::WouldBlock).into()),_=>unreachable!()
    }''')
    write("record",r)
