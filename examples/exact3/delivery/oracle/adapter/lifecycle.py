def install_lifecycle(body,here,read,write):
    b=read("boot")
    b=b[:b.index("    pub fn suspend(")]+(here/"lifecycle.rs").read_text()+b[b.index("    pub fn mark_healthy("):]
    b=b[:b.index("    pub(crate) fn report_unhealthy_launch(")]+(here/"report.rs").read_text()+b[b.index("    fn change_boot("):]
    b=body(b,"    fn owned_attempt<",'''
        if !self.owns(Some(id),boot.activation){return Err(Error::StaleBoot);}
        pending(boot,id)''')
    b=body(b,"    fn open_crash_marker_file(",'''
        let path=self.root.join("crash");
        let mut op=0;
        let mut error=None;
        let mut exists=false;
        let mut file=None;
        let mut bytes=[0;17];
        loop {
            op=delivery_k::lifecycle::del_arm(op,error.is_some(),exists,id.0,&mut bytes).unwrap();
            match op{
                4=>return Ok(CrashMarker{file:file.unwrap(),first_pixel_ms}),
                5=>return Err(Error::StaleBoot),
                6=>return Err(error.unwrap()),_=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>exists=self.marker(id)?.is_some(),
                    2=>record::write_bytes(&path,&bytes)?,
                    3=>{file=record::open_existing(&path,true)?;exists=file.is_some();},
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }''')
    write("boot",b)
    write("record",body(read("record"),"    pub fn next_activation(",'''
        let mut fields=[self.activation,self.abnormal as u64,self.pending.is_some() as u64,self.failed_recovery.is_some() as u64];
        if !delivery_k::lifecycle::del_next_attempt(&mut fields).unwrap(){return Err(Error::LaunchRecord);}
        self.activation=fields[0];
        self.abnormal=fields[1] as u8;
        if fields[2]==0{self.pending=None;}
        if fields[3]==0{self.failed_recovery=None;}
        Ok(())'''))
    r=body(read("record"),"    pub fn targets_floor(",'''
        delivery_k::record::del_record_floor(self.targets_floor,self.active.map_or(0,|r|r.id.sequence)).unwrap()''')
    r=body(r,"    pub fn selection(",'''
        if delivery_k::record::del_record_selection(self.active.is_some(),false).unwrap(){
            ActiveRelease::Staged(self.active.unwrap().id)
        }else{ActiveRelease::Embedded}''')
    write("record",r)
    b=body(read("boot"),"fn pending(",'''
    let p=boot.pending.as_mut();
    if delivery_k::record::del_read_attempt(p.is_some(),p.as_ref().map_or(0,|a|a.id.0),id.0).unwrap(){
        Ok(p.unwrap())
    }else{Err(Error::StaleBoot)}''')
    b=body(b,"    fn marker_crashed(",'''
        let stamp=self.marker(id)?.flatten();
        Ok(delivery_k::boot::del_abnormal(2,false,false,false,true,stamp.is_some(),first_pixel_ms,stamp.unwrap_or_default()).unwrap()==1)''')
    write("boot",b)
