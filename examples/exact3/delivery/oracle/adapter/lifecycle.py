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
