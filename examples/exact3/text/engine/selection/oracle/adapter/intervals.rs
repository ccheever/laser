                for &(left,right) in &available {
                    assert!(choices.interval(0,left.raw(),right.raw()).unwrap());
                }
                let selected = loop {
                    let action=choices.ask(0,p.settings.width.raw()).unwrap();
                    if action==2 { break None; }
                    let interval=available[choices.position(0).unwrap() as usize];
                    if action==0 { break Some(interval); }
                    let band=geometry(interval.0,interval.1,false);
                    let used=Measure::new(p,self.start,band.tab)
                        .through(p,end,false,&mut Budget::new(u32::MAX)).unwrap();
                    let fits=engine_k::lu_fits(engine_k::te_selection_total(indent,used).unwrap(),band.span).unwrap();
                    assert!(choices.reply(0,fits).unwrap());
                    if fits { break Some(interval); }
                };
                if let Some(b)=selected {
