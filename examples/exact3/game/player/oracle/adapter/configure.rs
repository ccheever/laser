        let step=|phase,previous,failed|laser_k::ply_control(phase,previous,sample_rate_hz,
            self.bank_bytes.len() as u64,failed).unwrap();
        let open=step(0,0,false);
        if open.action==0 {
            return Err(Refusal(format!(
                "unsupported audio sample rate {sample_rate_hz} Hz; expected {MIN_AUDIO_SAMPLE_RATE}..={MAX_AUDIO_SAMPLE_RATE}"
            )));
        }
        let mut player=Player::new(open.rate,self.hz,self.delay_ticks,self.held);
        player.input.reserve(open.reserve as usize);
        player.input.extend_from_slice(&self.bank_bytes);
        let reserve=step(open.action,0,player.open()!=0);
        if reserve.action==2 {
            return Err(Refusal(format!("failed to open audio player at {sample_rate_hz} Hz: {}",player.sentence())));
        }
        player.reserve(reserve.commands as usize,reserve.chunk as usize);
        player.input.clear();
        player.paused=self.pause_bits.load(Ordering::Acquire);
        let acquire=step(reserve.action,0,false);
        assert_eq!(acquire.action,4);
        let mut slot=self.mixer.lock().unwrap_or_else(|e|e.into_inner());
        let mut ring=self.ring.lock().unwrap_or_else(|e|e.into_inner());
        let publish=step(acquire.action,slot.generation,false);
        assert_eq!(publish.action,5);
        ring.clear();
        slot.player=Some(player);
        slot.rate=publish.rate;
        slot.generation=publish.generation;
        self.stream_state.store(publish.stream,Ordering::Release);
        Ok(())
