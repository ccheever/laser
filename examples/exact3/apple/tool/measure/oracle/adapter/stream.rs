        let mut state=[0;6];
        let mut product=Vec::new();
        let mut scratch=Vec::new();
        let whole=loop {
            match lines.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(Ok(line))=>{
                    let line=String::from_utf8_lossy(&line);
                    product.resize(product.len().max(line.len()),0);
                    scratch.resize(line.len(),0);
                    assert_eq!(k::at_measure_receive(line.as_bytes(),launch.as_bytes(),&mut state,&mut product,&mut scratch).unwrap(),0);
                }
                Err(mpsc::RecvTimeoutError::Disconnected)=>break true,
                Ok(Err(_))|Err(mpsc::RecvTimeoutError::Timeout)=>break false,
            }
            if Instant::now()>=until {break false}
        };
        let status=match ended(&mut child,until)? {None=>0,Some(false)=>1,Some(true)=>2};
        match k::at_measure_end(state[1] as u32,state[0] as u32,status,whole).unwrap(){
            7=>{
                product.truncate(state[5] as usize);
                Ok(Mark{product:String::from_utf8(product).unwrap(),launch:launch.into(),
                    process_start:f64::from_bits(state[2]),present_target:f64::from_bits(state[3]),ms:f64::from_bits(state[4])})
            }
            code=>Err(mark_failure(code))
        }
