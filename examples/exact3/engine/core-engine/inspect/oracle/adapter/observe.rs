        if let Some(path)=std::env::var_os("INSPECT_INPUTS") {
            use std::io::Write;
            let hex=|s:&[u8]| s.iter().map(|b|format!("{b:02x}")).collect::<String>();
            let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            writeln!(file,"{seeds} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {acked} {flight} {stamp} {} {} {}",
                vp.width.to_bits(),vp.height.to_bits(),vp.font.to_bits(),hex(self.url.as_bytes()),
                env.fold.posture,env.fold.cols,env.fold.rows,env.fold.separating,env.regions.present,
                env.keyboard_height.to_bits(),self.window.rooted,self.window.back_to_first_tab,
                self.session.is_some(),hex(&fragment),work as u64-k::ce_inspect_work_start().unwrap(),self.view.generation,self.next_turn_index(),
                cfg!(exact_native),self.queue.len(),self.window.intents.len(),self.window.surface_messages.len()).unwrap();
        }
