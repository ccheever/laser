    let mut line_buf: Vec<Line> = Vec::with_capacity(16);
    let mut flow=crate::flow_k::host::Session::new(1).unwrap();
    flow.create(0).unwrap();
    assert!(flow.flow_begin(0,corpus.paragraphs.len() as u32,emit_all,scroll_y.to_bits(),viewport_h.to_bits()).unwrap());
    let mut row=[0;3];
    let (mut block,mut height,mut lines)=(0,0,0);
    let t0=Instant::now();
    {
        let mut shaper=state.shaper.borrow_mut();
        loop {
            let op=flow.flow_step(0,block,height,lines,&mut row).unwrap();
            match op {
                1 => {
                    let p=&corpus.paragraphs[row[0] as usize];
                    let metrics=p.core.measure_block(offer,None).into_inner();
                    (block,height,lines)=(0,metrics.height.raw(),metrics.line_count as u32);
                }
                2|3|4 => {
                    if op!=3 {
                        let p=&mut corpus.paragraphs[row[0] as usize];
                        p.settings=bench_settings(w_f64,p.settings.direction);
                        let mut job=p.job();
                        line_buf.clear();
                        while let Poll::Ready(Some(line))=job.next(p,&mut *shaper,None,&mut Budget::new(u32::MAX)) {
                            line_buf.push(line);
                        }
                        (block,height)=line_buf.last().map_or((0,0),|l|(l.block.raw(),l.height.raw()));
                        lines=line_buf.len() as u32;
                    }
                    if op!=2 {
                        append_visible_record(&mut wire,row[0],f32::from_bits(row[1]),f32::from_bits(row[2]),&line_buf);
                    }
                }
                5 => break,
                _ => unreachable!("invalid K reflow operation"),
            }
        }
    }
    let reflow_ns=t0.elapsed().as_nanos().min(u64::MAX as u128) as u64;
    assert!(flow.flow_end(0,reflow_ns,&mut wire).unwrap());
