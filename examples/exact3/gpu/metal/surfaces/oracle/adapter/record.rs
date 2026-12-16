        let mut signal=gm_surface_slots::GmSignal::default();
        if gm_surface_slots::gm_surfaces_listen(&mut signal,submission.0,ticket.is_some(),self.presentations.is_some()).unwrap() {
            let log=self.presentations.clone();
            let signal=std::sync::Mutex::new(signal);
            ffi::record_presented(drawable,move |shown| {
                let actions={
                    let mut row=signal.lock().unwrap_or_else(|e|e.into_inner());
                    gm_surface_slots::gm_surfaces_deliver(&mut row,submission.0,shown.is_ok()).unwrap()
                };
                if actions&1!=0 {
                    let time=if actions&4==0 { Some(shown.as_ref().unwrap().1) } else { None };
                    ticket.as_ref().unwrap()(time);
                }
                if actions&2!=0 {
                    let mut log=log.as_ref().unwrap().lock().unwrap_or_else(|e|e.into_inner());
                    let mut row=gm_surface_slots::GmPresentationLog {
                        count:log.len().try_into().unwrap(), ..Default::default()
                    };
                    if gm_surface_slots::gm_surfaces_log(&mut row).unwrap()==1 { log.pop_front(); }
                    log.push_back(pacing::Presented{submission,shown});
                }
            });
        }
