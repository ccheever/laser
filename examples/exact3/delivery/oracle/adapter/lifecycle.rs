    pub fn suspend(&mut self,launch:&Launch,generation:Generation)
        ->std::result::Result<SuspendedLaunch,SuspendError>{
        let mut generation=Some(generation);
        let mut op=0;
        let mut error=None;
        loop {
            op=delivery_k::lifecycle::del_suspend(op,error.is_some(),launch.boot_id.is_some()).unwrap();
            match op{
                1=>error=self.mark_backgrounded(launch.boot_id.unwrap()).err(),
                2=>drop(generation.take()),
                3=>return Ok(SuspendedLaunch{root:self.root.clone(),active:launch.active,
                         boot_id:launch.boot_id,activation_epoch:launch.activation_epoch}),
                4=>return Err(SuspendError{error:error.unwrap(),generation:generation.unwrap()}),
                _=>unreachable!()
            }
        }
    }

    fn owns(&self,id:Option<BootId>,epoch:u64)->bool{
        let owner=self.launch_owner.as_ref();
        delivery_k::lifecycle::del_owner(owner.is_some(),id.is_some(),owner.map_or(0,|o|o.id.0),
                owner.map_or(0,|o|o.activation),id.map_or(0,|n|n.0),epoch).unwrap()
    }

    pub fn abandon_launch(&mut self,launch:&Launch,generation:Generation){
        if self.owns(launch.boot_id,launch.activation_epoch){self.launch_owner=None;}
        drop(generation);
    }

    pub fn resume(&mut self,suspended:&SuspendedLaunch,schema_version:u32)->Result<Generation>{
        let mut generation=None;
        let mut _lock=None;
        let mut boot=None;
        let mut lease=None;
        let mut error=None;
        let mut op=0;
        let mut same_epoch=false;
        let mut same_release=false;
        let mut readable=false;
        let mut current=false;
        let mut pre=false;
        loop{
            op=delivery_k::lifecycle::del_resume(op,error.is_some(),suspended.root==self.root,same_epoch,
                    same_release,readable,suspended.boot_id.is_some(),current,lease.is_some(),pre).unwrap();
            match op{
                8=>return Ok(generation.unwrap()),
                9=>return Err(Error::StoreOwner),
                10=>return Err(Error::StaleRelease),
                11=>return Err(Error::Schema("resumed release cannot read on-disk state")),
                12=>return Err(Error::StaleBoot),
                13=>return Err(error.unwrap()),_=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>generation=Some(self.open_generation(suspended.active)?),
                    2=>{
                        let (l,b,s)=self.lock_selection(None)?;
                        same_epoch=b.activation==suspended.activation_epoch;
                        same_release=self.launch_selection(&b,&s)==suspended.active;
                        _lock=Some(l);
                        boot=Some(b);
                    },
                    3=>{
                        let schema=match suspended.active{
                            ActiveRelease::Embedded=>self.embedded,
                            ActiveRelease::Staged(_)=>boot.as_ref().unwrap().active.ok_or(Error::StaleRelease)?.schema,
                        };
                        readable=schema.reads(schema_version);
                    },
                    4=>{
                        let p=boot.as_ref().unwrap().pending.as_ref();
                        current=p.map(|a|a.id)==suspended.boot_id;
                        pre=p.is_some_and(|p|matches!(p.stage,BootStage::PreFirstPixel{..}));
                    },
                    5=>lease=self.launch_lease(boot.as_ref().unwrap().activation)?,
                    6=>{
                        let b=boot.as_mut().unwrap();
                        let BootStage::PreFirstPixel{armed,..}=&mut b.pending.as_mut().unwrap().stage else{unreachable!()};
                        *armed=true;
                        self.write_boot(b)?;
                    },
                    7=>self.launch_owner=Some(LaunchOwner{activation:boot.as_ref().unwrap().activation,
                        id:suspended.boot_id.unwrap(),_lease:lease.take().unwrap()}),
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
    }

