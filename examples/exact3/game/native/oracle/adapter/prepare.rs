    fn prepare(&mut self)->Result<Presented,String>{
        let mut lost=self.device.is_lost();
        let (mut request,mut reply,mut expired)=(0,0,false);
        let mut at=None;
        let mut error=None;
        loop{
            request=gn::gn_prepare(request,reply,lost,self.read.is_some(),expired).unwrap();
            reply=match request{
                1=>{
                    let attached=self.attach()?;
                    expired=self.claimed.is_some_and(|t|t.elapsed()>=CLAIMED);
                    attached.into()
                }
                2=>{self.device.read_window(SURFACE,self.read.take().unwrap())?;0}
                3=>self.device.holds_drawable(SURFACE).into(),
                4=>match self.device.metal_pacing(SURFACE){
                    Some(Pacing::Undetached)=>1,
                    Some(Pacing::NextDrawable(_)) if MetalDevice::has_display_link()=>{
                        let now=Instant::now();
                        at=Some(now);
                        if restart_due(self.repaced,now){2}else{0}
                    }
                    _=>0
                }
                5=>{self.repaced=at;let _=self.device.pace_metal_layer(SURFACE,None);0}
                6=>match self.device.acquire_drawable(SURFACE,WAIT){
                    Ok(done)=>done.into(),
                    Err(e)=>{error=Some(e);lost=self.device.is_lost();2}
                }
                10=>return Ok(Presented::Shown),
                11=>return Ok(Presented::Again),
                12=>return Ok(Presented::Lost),
                13=>return Ok(Presented::Device),
                14=>return Err(format!("window acquire: {}; fix: recover the device",error.unwrap())),
                _=>unreachable!()
            }
        }
    }
