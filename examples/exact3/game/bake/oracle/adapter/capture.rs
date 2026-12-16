    let mut job=[0;4];
    let mut table=None;
    let mut fresh=None;
    let mut world=None;
    let mut acc=CaptureAccumulator::default();
    let mut op=||k::gb_capture(&mut job,spec.frames,&probes,spec.compute_shaders.is_some(),spec.render_shaders.is_some(),true).unwrap();
    let mut request=op();
    loop {
        let index=job[1];
        match request {
            1=>table=Some(expected_table_with_assets(spec,target)?),
            2=>fresh=Some((spec.make_world)(target.capabilities(),true)
                .map_err(|e|format!("{}: construct hosted world failed: {}",spec.name,e.0))?),
            3=>{
                let made=fresh.take().unwrap().into_made(None,WallTime(0))
                    .map_err(|e|format!("{}: into_made failed: {}",spec.name,e.0))?;
                let Made::Ready{world:w,..}=made else{
                    return Err(format!("{}: fresh bake world unexpectedly set save aside",spec.name));
                };
                world=Some(w);
            }
            4=>world.as_mut().unwrap().shaders(target.target_format(),1,&mut |_|Ok(()))
                .map_err(|e|format!("{}: bind bake target format failed: {}",spec.name,e.0))?,
            5=>{world.as_mut().unwrap().view(spec.view)
                .map_err(|e|format!("{}: attach bake view failed: {}",spec.name,e.0))?;}
            6|7=>{
                let mut c=[0;3];
                assert!(k::gb_clock(index,spec.period_ns,&mut c).unwrap());
                let clock=FrameClock{began:HostTime(c[0]),target:HostTime(c[1]),period:c[2]};
                let w=world.as_mut().unwrap();
                if request==6{
                    let p=&spec.probes[job[3] as usize];
                    w.admit(Input::Post{at:clock.began,text:p.post})
                        .map_err(|e|format!("{}: scripted bake probe {:?} at frame {index} was refused: {}",spec.name,p.post,e.0))?;
                }else{
                    let mut frame=Frame{commands:vec![],bytes:vec![]};
                    w.frame(clock,&mut frame)
                        .map_err(|e|format!("{}: capture frame {index} failed: {}",spec.name,e.why.0))?;
                    acc.scan_frame(spec.name,&frame)?;
                }
            }
            8=>acc.add_declared_compute(spec.name,&spec.compute_shaders.unwrap()(target.capabilities()))?,
            9=>acc.add_declared_render(spec.name,&spec.render_shaders.unwrap()(target.capabilities()))?,
            10=>return acc.finalize(spec.name,table.take().unwrap()),
            _=>unreachable!()
        }
        request=k::gb_capture(&mut job,spec.frames,&probes,spec.compute_shaders.is_some(),spec.render_shaders.is_some(),true).unwrap();
    }
