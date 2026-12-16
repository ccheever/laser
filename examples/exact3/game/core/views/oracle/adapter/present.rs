    fn views_run(&mut self, settings:&Settings, explicit:bool) -> Result<PresentReport, PresentMismatch> {
        let mut proof=None;
        let mut dependencies=None;
        let mut report=None;
        let mut difference=None;
        let mut run=crate::kv::GcViewsProof::default();
        #[cfg(debug_assertions)]
        let request=settings.prove_present;
        #[cfg(not(debug_assertions))]
        let request=false;
        #[cfg(all(test, debug_assertions))]
        let (faults,bit)=(self.scopes.faults.get(),crate::PresentFault::RepackProof as u32);
        #[cfg(not(all(test, debug_assertions)))]
        let (faults,bit)=(0,0);
        loop {
            let phase=crate::kv::gc_views_present_next(&mut run,cfg!(debug_assertions),explicit,
                request,cfg!(test),difference.is_some(),faults,bit).unwrap();
            match phase {
                1=>{
                    let (looks,claims)=self.looks.views_snapshot();
                    let (scopes,words)=self.scopes.views_detach();
                    dependencies=Some(words);
                    proof=Some((looks,scopes,claims));
                }
                #[cfg(all(test, debug_assertions))]
                10=>proof.as_mut().unwrap().0.repack_proof(),
                #[cfg(all(test, debug_assertions))]
                11=>assert!(self.looks.storage_matches(&proof.as_ref().unwrap().0),"proof clone preserves storage"),
                12=>proof.as_mut().unwrap().2.capture(self.read().revision().0,dependencies.take().unwrap(),&self.world.breaks.borrow()),
                2=>{
                    self.whole();
                    let read=Read{world:&self.world,epochs:&self.epochs,recorder:None};
                    report=Some(present::present(read,&mut self.looks,&mut self.scopes,settings,self.calls.present,None));
                }
                #[cfg(debug_assertions)]
                3=>crate::warn::after_present(self,report.as_ref().unwrap()),
                4=>{
                    let (looks,scopes,claims)=proof.as_mut().unwrap();
                    let breaks=claims.resume(looks,scopes);
                    present::present(self.read(),looks,scopes,settings,self.calls.present,Some(breaks));
                }
                5=>difference=self.looks.views_difference(&proof.as_ref().unwrap().0),
                6=>return Ok(report.unwrap()),
                7=>{
                    let (owner,id)=difference.unwrap();
                    let name=self.world.schema.name(id);
                    let bytes=name.unwrap_or_default().as_bytes();
                    let mut dst=vec![0;bytes.len().max(18)];
                    let n=crate::kv::gc_views_look_name(name.is_some(),bytes,id,&mut dst).unwrap();
                    assert_ne!(n,u32::MAX);
                    dst.truncate(n as usize);
                    let look=String::from_utf8(dst).unwrap();
                    return Err(PresentMismatch{owner,look});
                }
                _=>unreachable!(),
            }
        }
    }

    pub fn present(&mut self, settings:&Settings)->PresentReport {
        self.views_run(settings,false).unwrap_or_else(|e|panic!("{e}"))
    }

    pub fn present_all(&mut self, settings:&Settings)->Result<PresentReport,PresentMismatch>{
        self.views_run(settings,true)
    }

    // Scene's present callback has no declarations. Pass this same
    // callback to the active and detached presentation drivers.
    pub(super) fn views_scene_present(_: &Read, _: &mut Present, _: &Settings) {
        let mut scene = crate::scene::host::Session::new(1).unwrap();
        scene.create(0).unwrap();
        assert_eq!(scene.present(0).unwrap(),1,"resize Scene presentation refused");
    }

