def install_boot(body,here,read,write):
    s=read("boot")
    s=s[:s.index("    pub(crate) fn begin_launch_locked(")]+(here/"boot.rs").read_text()+s[s.index("    fn launch_lease("):]
    s+="""
fn pack_attempt(p:&Attempt)->delivery_k::boot::DelAttempt {
    use delivery_k::boot::DelAttempt;
    match p.stage {
        BootStage::Closed=>DelAttempt::default(),
        BootStage::PreFirstPixel{armed,crashed}=>DelAttempt{stage:1,armed:armed as u64,crashed:crashed as u64,..Default::default()},
        BootStage::PostFirstPixel{first_pixel_ms,crashed}=>DelAttempt{stage:2,crashed:crashed as u64,first:first_pixel_ms,..Default::default()},
    }
}
"""
    s=body(s,"    fn launch_lease(",'''
        let mut bytes=[0;32];
        let at=delivery_k::boot::del_launch_name(activation,&mut bytes).unwrap() as usize;
        let path=self.root.join(std::str::from_utf8(&bytes[at..]).unwrap());
        record::try_lock(record::lock_file(&path)?,false)''')
    s=body(s,"fn inside_window(","delivery_k::boot::del_window(first_pixel_ms,now_ms).unwrap()")
    s=s[:s.index("        if self\n            .first_pixel_ms")]+"""
        let mut stamp=[0;9];
        if !delivery_k::boot::del_stamp(self.first_pixel_ms.is_some(),self.first_pixel_ms.unwrap_or_default(),now_ms,&mut stamp).unwrap(){return false;}
"""+s[s.index("        #[cfg(unix)]"):]
    for i,name in enumerate(["first_pixel","abnormal_exit","clean_exit","backgrounded","healthy"],1):
        call="self.transition(id,"+("0" if i in (3,4) else "now_ms")+","+str(i)+")"
        s=body(s,"    pub fn mark_"+name+"(",call)
    s=body(s,"    fn abnormal(",'''
        let s=pack_attempt(attempt);
        let classify=|read:bool,stamp:Option<u64>|delivery_k::boot::del_abnormal(s.stage as u32,s.armed!=0,s.crashed!=0,
                prior==PriorTermination::OsTermination(attempt.id),read,stamp.is_some(),s.first,stamp.unwrap_or_default()).unwrap();
        let mut answer=classify(false,None);
        if answer==2 {answer=classify(true,self.marker(attempt.id)?.flatten());}
        Ok(answer==1)''')
    s=body(s,"    fn demote(",'''
        let different=boot.active.zip(boot.healthy).is_some_and(|(a,h)|a.id!=h.id);
        let reads=boot.healthy.is_some_and(|h|h.schema.reads(schema_version));
        let decide=|eligible,verified|delivery_k::boot::del_demote(boot.active.is_some(),eligible,reads,verified,
            self.embedded.reads(schema_version),boot.quarantine,boot.activation).unwrap();
        let mut choice=decide(different,false);
        let mut pin=None;
        if choice==1 {
            pin=self.verify_recovery(boot.healthy.unwrap()).ok();
            choice=decide(false,pin.is_some());
        }
        let release=match choice {
            0=>return Ok(None),
            2|3=>boot.active.unwrap().id,
            4=>return Err(Error::BootStage),
            5=>return Err(Error::LaunchRecord),
            _=>unreachable!(),
        };
        boot.quarantine+=1;
        boot.active=boot.healthy.take().filter(|_|choice==2);
        boot.stable=choice==2;
        boot.next_activation()?;
        drop(pin);
        Ok(Some(QuarantinedRelease{release,reason:reason.into()}))''')
    write("boot",s)
    write("lib",body(read("lib"),"    pub fn reads(","delivery_k::boot::del_schema_reads(self.min_read,self.max_read,version).unwrap()"))
    s=read("boot")
    a=s.index("        #[cfg(unix)]")
    b=s.index("\n    }",a)
    s=s[:a]+'''
        loop {
            #[cfg(unix)]
            let result=rustix::io::pwrite(&self.file,&stamp,8).map_err(std::io::Error::from);
            #[cfg(windows)]
            let result=std::os::windows::fs::FileExt::seek_write(&self.file,&stamp,8);
            let interrupted=matches!(&result,Err(e) if e.kind()==std::io::ErrorKind::Interrupted);
            match delivery_k::host::del_mark_write(cfg!(unix),interrupted,result.unwrap_or_default() as u64).unwrap(){
                1=>continue,2=>return true,3=>return false,_=>unreachable!()
            }
        }'''+s[b:]
    s=body(s,"    pub fn crash_marker(","Ok(self.access_marker(id,false)?.unwrap())")
    s=body(s,"    pub(crate) fn open_crash_marker_if_open(","self.access_marker(id,true)")
    s+="""
impl Delivery {
    fn access_marker(&self,id:BootId,optional:bool)->Result<Option<CrashMarker>>{
        let (_lock,mut boot,_)=self.lock_boot(None)?;
        let state=pack_attempt(self.owned_attempt(&mut boot,id)?);
        let first=match delivery_k::host::del_marker_access(state.stage as u32,optional).unwrap(){
            1=>None,2=>Some(state.first),3=>return Ok(None),4=>return Err(Error::BootStage),
            _=>unreachable!(),
        };
        self.open_crash_marker_file(id,first).map(Some)
    }
}
"""
    s=body(s,"    fn marker(","""
        let mut file=None;
        let mut bytes=[0;17];
        let mut time=[0];
        let mut error=None;
        let mut op=0;
        loop {
            op=delivery_k::host::del_read_marker(op,error.is_some(),file.is_some()).unwrap();
            match op{
                1=>match record::open(&self.root.join("crash")){
                    Ok(f)=>file=f,Err(e)=>error=Some(e),
                },
                2=>error=file.as_mut().unwrap().read_exact(&mut bytes).err().map(Error::Io),
                3=>return Ok(match delivery_k::boot::del_marker(&bytes,id.0,&mut time).unwrap(){
                    0=>None,1=>Some(None),2=>Some(Some(time[0])),_=>unreachable!()
                }),
                4=>return Ok(None),5=>return Err(error.unwrap()),_=>unreachable!()
            }
        }""")
    write("boot",s)
