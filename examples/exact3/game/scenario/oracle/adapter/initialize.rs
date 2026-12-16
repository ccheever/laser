        let mut st=[0;3];
        let mut recorder=None;
        let mut delivery=None;
        let mut delivered=Vec::new().into_iter();
        let mut total=0;
        let mut cue_names=vec![];
        let mut journal=vec![];
        let mut views=vec![];
        let specs=start.views.iter().map(Screen::capture).collect::<Vec<_>>();
        let mut renderer=None;
        let mut error=None;
        #[cfg(debug_assertions)]
        let restart=scenario.fault==Some(ScenarioFault::RecordAfterInitialDelivery);
        #[cfg(not(debug_assertions))]
        let restart=false;
        let tags=scenario.lines.rows.chunks_exact(2).map(|r|r[0]).collect::<Vec<_>>();
        let record=scenario_k::sc_wants_record(&tags).unwrap();
        loop{
            let op=scenario_k::sc_initialize(&mut st,record,restart,error.is_none(),total,start.views.len().try_into().unwrap()).unwrap();
            match op{
                0=>break,
                1=>sim.hold_confirmation(),
                2=>match Recorder::start(&sim,1){
                    Ok(r)=>recorder=Some(r),
                    Err(e)=>error=Some(run_text!(23,e.code(),e))
                },
                3=>{
                    delivery=Some(Delivery::new(sim.lifetime()));
                    match sim.deliver(delivery.as_mut().unwrap(),Policy::Live){
                        Ok(rows)=>{total=rows.len().try_into().unwrap();delivered=rows.into_iter().collect::<Vec<_>>().into_iter();}
                        Err(e)=>error=Some(e.to_string())
                    }
                }
                4=>cue_names=G::registration().lists().iter().flat_map(|l|l.cues)
                    .map(|kind|(kind.id,kind.name.to_owned())).collect(),
                5=>journal.push(journal_entry(&cue_names,delivered.next().unwrap())),
                6=>{
                    drop(recorder.take());
                    recorder=Some(Recorder::start(&sim,1).expect("the start it replaces was admitted"));
                }
                7=>views.push(specs[st[2] as usize].make()),
                8=>renderer=Some((scenario.renderer)()),
                10=>return Err(error.unwrap()),
                _=>unreachable!()
            }
        }
        let journal_start=st[1] as usize;
        let renderer=renderer.unwrap();
        let delivery=delivery.unwrap();
