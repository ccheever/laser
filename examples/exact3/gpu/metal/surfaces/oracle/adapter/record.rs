        let mut signal=gm_surface_actions::GmSignal::default();
        let actions=gm_surface_actions::gm_surfaces_register(&mut signal,self.first_picture_presented(),submission.0,ticket.is_some(),self.presentations.is_some()).unwrap();
        if actions&1!=0 {
            ffi::on_presented(cmd, drawable, self.first_picture_presented.clone());
        }
        if actions&2!=0 {
            let log=self.presentations.clone();
            let signal=std::sync::Mutex::new(signal);
            ffi::record_presented(drawable,move |shown| {
                let mut payload=gm_surface_actions::GmPresented::default();
                let (drawable,bits)=shown.as_ref().map(|(id,time)|(*id as u64,time.to_bits())).unwrap_or_default();
                let actions={
                    let mut row=signal.lock().unwrap_or_else(|e|e.into_inner());
                    gm_surface_actions::gm_surfaces_record(&mut row,submission.0,drawable,bits,shown.is_ok(),&mut payload).unwrap()
                };
                if actions&1!=0 {
                    let time=(payload.error==0).then(||f64::from_bits(payload.shown_bits));
                    ticket.as_ref().unwrap()(time);
                }
                if actions&2!=0 {
                    let mut log=log.as_ref().unwrap().lock().unwrap_or_else(|e|e.into_inner());
                    let mut row=gm_surface_slots::GmPresentationLog {
                        count:log.len().try_into().unwrap(), ..Default::default()
                    };
                    if gm_surface_slots::gm_surfaces_log(&mut row).unwrap()==1 { log.pop_front(); }
                    let shown=shown.map(|_|(payload.drawable_id as usize,f64::from_bits(payload.shown_bits)));
                    log.push_back(pacing::Presented{submission:SubmissionId(payload.submission),shown});
                }
            });
        }
