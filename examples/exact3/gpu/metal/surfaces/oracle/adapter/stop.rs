    fn pacing_tag(&self) -> u32 {
        match self.pacing {
            pacing::Paced::Off(_) => 0,
            pacing::Paced::Link(_) => 1,
            pacing::Paced::Stopping(..) => 2,
            pacing::Paced::Undetached(_) => 3,
        }
    }
    pub(super) fn settle(&mut self) -> Result<(),String> {
        let stopping=matches!(self.pacing,pacing::Paced::Stopping(..));
        if gm_surfaces::gm_surfaces_settle(stopping,0).unwrap()==0 { return Ok(()); }
        let pacing::Paced::Stopping(pacer,reason)=&mut self.pacing else { unreachable!() };
        let reason=*reason;
        let status=pacer.detached();
        let tag=match status {None=>0, Some(Ok(()))=>1, Some(Err(_))=>2};
        match gm_surfaces::gm_surfaces_settle(true,tag).unwrap() {
            1 => Ok(()),
            2 => self.fall_back(reason),
            3 => {
                let failure=status.unwrap().unwrap_err();
                self.pacing=pacing::Paced::Undetached(failure.clone());
                Err(failure)
            },
            _ => unreachable!()
        }
    }
    pub(super) fn stop_link(&mut self,reason:&'static str) -> Result<(),String> {
        #[cfg(all(test, any(target_os = "macos", target_env = "sim"), debug_assertions))]
        let wait=self.pacing.pacer().is_none_or(|p|p.seed()!=pacing_tests::PacingSeed::Unjoined);
        #[cfg(not(all(test, any(target_os = "macos", target_env = "sim"), debug_assertions)))]
        let wait=true;
        let pacing=gm_surface_slots::GmPaced{kind:self.pacing_tag(),..Default::default()};
        let start=gm_surface_slots::gm_surfaces_stop_at(pacing).unwrap();
        drive(start,0,wait as u64,|op| {
            match op {
                60 => {
                    let pacing::Paced::Link(pacer)=std::mem::replace(&mut self.pacing,pacing::Paced::Off(reason)) else {unreachable!()};
                    pacer.stop();
                    self.pacing=pacing::Paced::Stopping(pacer,reason);
                    self.source=NextDrawable::DisplayLink(None);
                },
                61 => self.enable_timeout()?,
                62 => (),
                63 => { let pacing::Paced::Stopping(pacer, _)=&mut self.pacing else { unreachable!() }; pacer.wait_detached(STOP_WAIT); },
                64 => self.settle()?,
                _ => unreachable!()
            }
            Ok(0)
        })
    }
