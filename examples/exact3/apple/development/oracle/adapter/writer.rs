        let released=json!(batch.released).to_string();
        let encode=|dst:&mut [u8]|crate::ffi::dev_tickets(&batch.cancelled,dst).unwrap() as usize;
        let mut cancelled=vec![0;encode(&mut [])];
        assert_eq!(encode(&mut cancelled),cancelled.len());
        let verdict=json!(batch.verdict).to_string();
        let inspection=batch.inspection.as_ref().map(|v|json!(v).to_string()).unwrap_or_default();
        let fill=|dst:&mut [u8]|crate::ffi::dev_batch(request.seq,released.as_bytes(),
            &cancelled,verdict.as_bytes(),inspection.as_bytes(),
            batch.work.keys as u64,batch.work.turns as u64,batch.work.ticket_visits as u64,dst).unwrap() as usize;
        let mut bytes=vec![0;fill(&mut [])];
        assert_eq!(fill(&mut bytes),bytes.len());
        let output=String::from_utf8(bytes).unwrap();
