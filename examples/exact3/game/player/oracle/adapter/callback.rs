        let active = self.active_sample_rate();
        let total = total_frames as u64;
        let step = |phase, offset, locked, slot, present| {
            laser_k::ply_callback(total,active,sample_rate_hz,slot,phase,offset,locked,present).unwrap()
        };
        match step(0,0,false,0,false).action {
            0 => return RenderOutcome::Rendered,
            2 => return RenderOutcome::RateMismatch(sample_rate_hz),
            3 => {}
            _ => unreachable!()
        }
        let mut lock=self.mixer.try_lock().ok();
        let slot=lock.as_ref().map_or(0,|s|s.rate);
        let present=lock.as_ref().is_some_and(|s|s.player.is_some());
        match step(3,0,lock.is_some(),slot,present).action {
            1 => {
                self.realtime_skips.fetch_add(1,Ordering::Relaxed);
                return RenderOutcome::Silence;
            }
            2 => return RenderOutcome::RateMismatch(sample_rate_hz),
            4 => {}
            _ => unreachable!()
        }
        let player=lock.as_mut().unwrap().player.as_mut().unwrap();
        if let Ok(mut ring)=self.ring.try_lock(){ring.drain_into_no_alloc(player);}
        player.paused=self.pause_bits.load(Ordering::Acquire);
        self.volume.apply(player);
        let mut offset=0;
        loop {
            let op=step(4,offset,true,slot,true);
            match op.action {
                5=>{
                    let n=op.frames as usize;
                    player.render(n);
                    write_chunk(op.offset as usize,&player.output[..n],&player.output[n..2*n]);
                    offset=op.offset+u64::from(op.frames);
                }
                6=>{
                    self.rendered_frames.fetch_add(op.offset,Ordering::Relaxed);
                    return RenderOutcome::Rendered;
                }
                _=>unreachable!()
            }
        }
