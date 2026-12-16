    fn lifecycle(&mut self,action:u32,reason:&str,now:u64)->Result<()> {
        let mut op=0;
        let mut error=None;
        let mut resumed=None;
        let mut marker=None;
        let mut recovered=None;
        let mut failed_generation=None;
        let mut failed=false;
        loop {
            let id=self.launch.boot_id;
            op=delivery_k::host::del_session(action,op,failed,self.generation.is_some(),
                self.suspended.is_some(),id.is_some(),self.healthy,self.launch.active==ActiveRelease::Embedded).unwrap();
            match op {
                20=>return Ok(()),
                21=>return Err(error.unwrap()),
                22=>return Err(Error::StaleRelease),
                23=>return Err(Error::StaleBoot),
                _=>{}
            }
            let completion=(||->Result<()>{
                match op {
                    1=>match self.store.suspend(&self.launch,self.generation.take().unwrap()){
                        Ok(s)=>self.suspended=Some(s),
                        Err(e)=>{self.generation=Some(e.generation);return Err(e.error);}
                    },
                    2|17=>self.marker.set(None),
                    3=>resumed=Some(self.store.resume(self.suspended.as_ref().unwrap(),self.schema_version)?),
                    4=>marker=self.store.open_crash_marker_if_open(id.unwrap())?,
                    5=>match self.store.suspend(&self.launch,resumed.take().unwrap()){
                        Ok(s)=>self.suspended=Some(s),
                        Err(e)=>{failed_generation=Some(e.generation);return Err(e.error);}
                    },
                    6=>self.store.abandon_launch(&self.launch,failed_generation.take().unwrap()),
                    7=>{
                        self.suspended=None;
                        self.generation=resumed.take();
                        self.marker.set(marker.take());
                    },
                    8=>recovered=Some(self.store.report_unhealthy_launch(id.unwrap(),reason,self.schema_version,now)?),
                    9=>{
                        self.launch=recovered.take().unwrap();
                        self.marker.set(None);
                        self.healthy=false;
                        self.generation=None;
                    },
                    10=>self.generation=Some(self.store.open_generation(self.launch.active)?),
                    11=>self.store.mark_first_pixel(id.unwrap(),now)?,
                    12=>self.marker.set(Some(self.store.crash_marker(id.unwrap())?)),
                    13=>self.first_pixel_ms=Some(now),
                    14=>self.store.mark_healthy(id.unwrap(),now)?,
                    15=>{self.healthy=true;self.marker.set(None);}
                    16=>self.store.mark_clean_exit(id.unwrap())?,
                    18=>self.store.mark_abnormal_exit(id.unwrap(),now)?,
                    19=>self.store.abandon_launch(&self.launch,self.generation.take().unwrap()),
                    _=>unreachable!(),
                }
                Ok(())
            })();
            failed=completion.is_err();
            if error.is_none(){error=completion.err();}
        }
    }

    fn json(active:ActiveRelease,status:bool,boot:Option<BootId>,pixel:Option<u64>,healthy:bool)->String {
        let (staged,seq,digest)=match active {
            ActiveRelease::Embedded=>(false,0,String::new()),
            ActiveRelease::Staged(id)=>(true,id.sequence,encode_hex(id.manifest_sha256)),
        };
        let mut buf=[0;512];
        let n=delivery_k::host::del_release_json(status,staged,boot.is_some(),pixel.is_some(),healthy,
            boot.map_or(0,|b|b.0),pixel.unwrap_or(0),seq,digest.as_bytes(),&mut buf).unwrap();
        String::from_utf8(buf[..n as usize].to_vec()).unwrap()
    }
