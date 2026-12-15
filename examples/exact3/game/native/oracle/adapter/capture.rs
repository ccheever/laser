        let (mut step,mut reply,mut result)=(0,0,None);
        loop {
            step=gn::gn_held_draw(step,reply,events.is_some(),skips).unwrap();
            reply=match step {
                1=>(time.now()<deadline).into(),
                2=>world.display.ready()?.into(),
                3=>{
                    let shown=world.draw(phase,read,&mut |f|{
                        frame.get_or_insert(digest(f));
                        if read && command.report.is_some(){
                            render_workload=Some(RenderWorkload::count(&f.commands));
                        }
                    })?;
                    match shown{
                        Shown::Done(picture)=>{result=picture;1}
                        Shown::Again=>2,
                        Shown::Lost(_)=>3
                    }
                }
                4=>{world.arrive()?;0}
                5=>matches!(time.wait(events.unwrap(),Duration::from_millis(5)),
                    Ok(Event::Close)|Err(RecvTimeoutError::Disconnected)).into(),
                6=>{
                    frames.push((tick,phase,frame.unwrap_or_default()));
                    return Ok((result,render_workload))
                }
                7=>break,
                8=>return Err("the window closed during a held run".into()),
                _=>unreachable!()
            }
        }
