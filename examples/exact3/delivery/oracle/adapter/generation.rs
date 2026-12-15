    pub fn open_generation(&mut self,selection:ActiveRelease)->Result<Generation>{
        let mut lock=None;
        let mut boot=None;
        let mut directory=None;
        let mut lease=None;
        let mut manifest=None;
        let mut _current_lock=None;
        let mut op=0;
        let mut error=None;
        let (mut matching,mut active,mut same_epoch)=(false,false,false);
        loop {
            op=delivery_k::files::del_generation(op,error.is_some(),selection==ActiveRelease::Embedded,
                    matching,active,same_epoch).unwrap();
            match op{
                7=>return Ok(Generation::installed(&self.root,manifest.unwrap(),lease.unwrap())),
                9=>return Ok(Generation::embedded(self.embedded_assets.clone(),self.embedded_directory.clone())),
                10=>return Err(Error::StaleRelease),
                11=>return Err(error.unwrap()),
                _=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>{
                        let (l,b,s)=self.lock_selection(None)?;
                        matching=self.launch_selection(&b,&s)==selection;
                        active=b.active.is_some();
                        lock=Some(l);
                        boot=Some(b);
                    },
                    2=>directory=Some(self.release_directory(boot.as_ref().unwrap().active.unwrap().id.manifest_sha256)?),
                    3=>lease=Some(pin(directory.as_ref().unwrap())?),
                    4=>drop(lock.take()),
                    5=>{
                        let r=boot.as_ref().unwrap().active.unwrap();
                        manifest=Some(Self::manifest_in(directory.as_ref().unwrap(),r.id.manifest_sha256,r.manifest_bytes)?.assets);
                    },
                    6=>{
                        let (l,b,s)=self.lock_selection(None)?;
                        same_epoch=b.activation==boot.as_ref().unwrap().activation;
                        matching=self.launch_selection(&b,&s)==selection;
                        _current_lock=Some(l);
                    },
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
    }

