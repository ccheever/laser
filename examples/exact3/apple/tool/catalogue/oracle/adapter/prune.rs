    fn prune(&self, incoming:u64) -> io::Result<()> {
        use std::os::unix::fs::MetadataExt;
        let (mut names,mut seconds,mut nanos,mut sizes)=(Vec::new(),Vec::new(),Vec::new(),Vec::new());
        let mut paths=Vec::new();
        for item in self.root.read_dir()? {
            let item=item?;
            let name=item.file_name();
            let key=name.as_encoded_bytes();
            let (mut stat,mut time)=(0,0);
            let (mut archive,mut modified,mut failure)=(None,None,None);
            loop {
                let op=at_bridge::at_store_stat(key,stat,time).unwrap();
                match op {
                    0=>break,
                    1=>match fs::metadata(item.path().join(ARCHIVE)) {
                        Ok(meta)=>{stat=1;archive=Some(meta.len());}
                        Err(e)=>{stat=if e.kind()==io::ErrorKind::NotFound {2} else {3};failure=Some(e);}
                    },
                    2=>match item.metadata().and_then(|m|m.modified().map(|_|m)) {
                        Ok(meta)=>{time=1;modified=Some(meta);}
                        Err(e)=>{time=if e.kind()==io::ErrorKind::NotFound {2} else {3};failure=Some(e);}
                    },
                    3|4=>{
                        let m=modified.unwrap();
                        seconds.push(m.mtime() as u64);
                        nanos.push(m.mtime_nsec() as u32);
                        names.extend_from_slice(key);
                        paths.push(item.path());
                        sizes.push(if op==3 {archive.unwrap()} else {0});
                        break;
                    }
                    5=>return Err(failure.unwrap()),
                    _=>unreachable!(),
                }
            }
        }
        let n=paths.len();
        let mut slots=vec![0;n];
        let count=at_bridge::at_store_prune(&names,&seconds,&nanos,&sizes,incoming,self.bytes,
            &mut slots,&mut vec![0;n],&mut vec![0;n],&mut vec![0;n]).unwrap();
        assert!(count>=0);
        for &index in &slots[..count as usize] {
            fs::remove_dir_all(&paths[index as usize])?;
        }
        Ok(())
    }
