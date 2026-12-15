        let period=self.forecast_period_ns();
        let mut mode=if !self.updates_enabled {0}else if self.source.is_none(){1}else{2};
        #[cfg(exact_world_snapshot)]
        if mode==2 && self.snapshot_sink.as_ref().is_some_and(|s|s.is_offscreen_probe()){mode=1;}
        #[cfg(all(test,debug_assertions))]
        if mode==1 && self.source.is_none() && self.seed==ExecutorSeed::FreshForecastEachWait{
            self.forecast_target=None;
        }
        if mode==2 {
            let source=self.source.as_ref().unwrap();
            let thread=wake.frame_thread();
            let paused={
                let mut slot=source.shared.slot();
                if slot.frame_thread.as_ref().is_none_or(|t|t.id()!=thread.id()){
                    slot.frame_thread=Some(thread);
                }
                slot.idle=0;
                slot.paused
            };
            if paused{resume_source(source,call_ns)?;}
        }
        let mut state=[self.forecast_target.unwrap_or_default(),0,0];
        loop{
            let interrupted=wake.interrupted();
            let now=if interrupted{call_ns}else{ffi::host_time_ns()};
            let mut choose=|fault,paused,pending,resizing,updated,resumed|{
                gm_executor::gm_executor_wait(&mut state,mode,call_ns,now,bound_ns,period,
                    deadline.unwrap_or_default(),deadline.is_some(),interrupted,
                    self.forecast_target.is_some(),fault,paused,pending,resizing,updated,resumed).unwrap()
            };
            let mut taken=None;
            let action=if mode==2 && !interrupted && deadline.is_none_or(|d|d>now){
                let mut slot=self.source.as_ref().unwrap().shared.slot();
                let action=choose(slot.fault.is_some(),slot.paused,slot.pending.is_some(),
                    slot.awaiting_resize,slot.last_update_ns,slot.last_resumed_ns);
                if action==7{return Err(slot.fault.take().unwrap());}
                if action==9{taken=slot.pending.take();}
                action
            }else{choose(false,false,false,false,0,0)};
            if mode==1{self.forecast_target=Some(state[0]);}
            match action {
                1=>return Ok(Wait::Wake),
                2=>return Ok(Wait::Deadline),
                3=>thread::park_timeout(Duration::from_nanos(state[1])),
                4=>thread::park(),
                5=>{
                    self.binding_live.store(true,Ordering::Release);
                    return Ok(Wait::Update{target:state[2],period,kind:TargetKind::Forecast,
                        binding:MetalFrameBinding{pending:None,live:self.binding_live.clone()}});
                }
                6=>return Ok(Wait::Rest),
                8=>resume_source(self.source.as_ref().unwrap(),now)?,
                9=>{
                    let pending=taken.unwrap();
                    let target=secs_to_ns(pending.update.target_presentation)
                        .or_else(||secs_to_ns(pending.update.target))
                        .unwrap_or_else(||now.saturating_add(period));
                    let handoff=self.source.as_ref().unwrap().executor_pending.clone();
                    let old=handoff.lock().unwrap_or_else(|e|e.into_inner()).replace(pending);
                    drop(old);
                    let period=self.update_period_ns(target);
                    self.binding_live.store(true,Ordering::Release);
                    return Ok(Wait::Update{target,period,kind:TargetKind::Display,
                        binding:MetalFrameBinding{pending:Some(handoff),live:self.binding_live.clone()}});
                }
                _=>unreachable!()
            }
        }
    }
