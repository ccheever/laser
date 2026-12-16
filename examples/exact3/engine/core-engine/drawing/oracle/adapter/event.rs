        let clock = &self.clock();
        let apply = |tag, session, generation, revision: &mut u64, secondary: Option<&mut u64>| {
            let mut stamps = [*revision, secondary.as_deref().copied().unwrap_or_default()];
            let rc = dk::ce_drawing_event(clock,tag,session,generation,&mut stamps).unwrap();
            assert!(rc < 2);
            *revision = stamps[0];
            if let Some(other)=secondary { *other=stamps[1]; }
            rc
        };
        if let Some(front)=self.core.queue.front_mut() {
            let action=match &mut front.event {
                Event::Shown{revision,input,..}=>match input.as_mut() {
                    #[cfg(exact_native)]
                    Event::Submit{target}=>apply(1,0,0,revision,Some(&mut target.revision)),
                    #[cfg(exact_native)]
                    Event::Native{target,..}=>apply(2,0,0,revision,Some(&mut target.revision)),
                    _=>apply(0,0,0,revision,None),
                },
                Event::Observed{record,..}=>apply(3,record.session,record.generation,&mut record.revision,None),
                #[cfg(exact_native)]
                Event::Native{target,..}=>apply(4,0,0,&mut target.revision,None),
                _=>0,
            };
            if action==1 {
                self.core.queue.pop_front();
                #[cfg(exact_back_fence_active)]
                let _=self.core.advance_back_fence_on_pop();
                return Verdict::Dropped;
            }
        }
