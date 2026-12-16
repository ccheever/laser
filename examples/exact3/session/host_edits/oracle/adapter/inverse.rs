        let bytes = match inputs.file(&path) {
            Ok(bytes) => bytes,
            Err(_) => return source_moved(self.at,&forward.file,&accepted.id,None),
        };
        let read = if style::parts::wide(bytes.len().max(forward.was.len()).max(end).max(forward.after_sha256.len())) {
            style::parts::inverse
        } else {
            style::parts::direct
        };
        let Some((after,diff))=read(&bytes,&forward.after_sha256,&forward.was,forward.start,end)
            else { return source_moved(self.at,&forward.file,&accepted.id,None); };
        let before = String::from_utf8(bytes).unwrap();
        let after = String::from_utf8(after).unwrap();
        let diff = std::str::from_utf8(&diff).unwrap()
            .split_terminator('\n').map(str::to_owned).collect();
        let mut inverse = SavedSplice::image(forward.file.clone(),&before,&after,forward.start,end,Some(&forward.written));
