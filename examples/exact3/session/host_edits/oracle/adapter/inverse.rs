        let bytes = match inputs.file(&path) {
            Ok(bytes) => bytes,
            Err(_) => return source_moved(self.at,&forward.file,&accepted.id,None),
        };
        let size = bytes.len().saturating_sub(forward.written.len()).saturating_add(forward.was.len());
        let mut after = vec![0;size.min(u32::MAX as usize)];
        let mut diff = vec![0;(4*bytes.len() as u64+2*forward.was.len() as u64+4).min(u32::MAX as u64) as usize];
        let count = k::ses_host_inverse(&bytes,forward.after_sha256.as_bytes(),forward.was.as_bytes(),
            forward.start.try_into().unwrap(),forward.written.len().try_into().unwrap(),
            &mut after,&mut diff).unwrap();
        if count == -3 {
            let text = std::str::from_utf8(&bytes).unwrap();
            let _ = &text[..forward.start];
            let _ = &text[..end];
            unreachable!();
        }
        if count < 0 { return source_moved(self.at,&forward.file,&accepted.id,None); }
        let before = String::from_utf8(bytes).unwrap();
        let after = String::from_utf8(after).unwrap();
        let diff = std::str::from_utf8(&diff[..count as usize]).unwrap()
            .split_terminator('\n').map(str::to_owned).collect();
        let mut inverse = SavedSplice::image(forward.file.clone(),&before,&after,forward.start,end,Some(&forward.written));
