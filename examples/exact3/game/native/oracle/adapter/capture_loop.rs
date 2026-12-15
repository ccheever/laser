        let mut state=[0,end,0,0,0];
        let mut request=0;
        let (mut image,mut metrics,mut report)=(None,None,None);
        let mut hash=0;
        loop {
            state[0]=now(&world);
            state[2]=lines.peek().map_or(0,|(at,_)|*at);
            request=gn::gn_capture(request,lines.peek().is_some(),consumes.is_some(),world.is(Seed::PausedEndsQuietly),&mut state).unwrap();
            match request{
                1=>{
                    let (at,line)=lines.next().unwrap();
                    match line{
                        Line::Draw(phase)=>{draw(&mut world,phase,false,frames)?;}
                        Line::Event(event)=>world.apply(event).and_then(|()|world.follow())?,
                        Line::Args(bytes)=>{
                            let event=InputEvent{at:Tick(at),player:Player(0),kind:InputKind::Arguments(bytes)};
                            world.session.input(event)?;
                        }
                    }
                }
                2=>{world.session.advance(state[4])?;}
                3=>world.serve()?,
                4=>{(image,metrics)=draw(&mut world,1.0,true,frames)?;}
                5=>report=Some(world.session.report(VIEW,1.0)?),
                6=>hash=world.session.hash()?,
                7=>return Ok(Drawn{
                    frames:std::mem::take(frames),picture:image,report:report.unwrap(),
                    render_workload:metrics,hash,sound:None
                }),
                8=>{
                    let at=state[0];
                    let args=data::encode(options.start.args());
                    let args:String=args.iter().map(|b|format!("{b:02x}")).collect();
                    return Err(format!("the world is paused at tick {at}, so the {} ticks asked for cannot run; fix: resume it in the script with a line `{at} args <hex>` whose arguments clear the game's pause (the run started with `{args}`)",end-at));
                }
                9=>return Err(format!("script tick {} is past the run's end at {end}; fix: raise --ticks",state[2])),
                10=>return Err(format!("script tick {} has run; fix: start the script at tick {start}",state[2])),
                _=>unreachable!()
            }
        }
