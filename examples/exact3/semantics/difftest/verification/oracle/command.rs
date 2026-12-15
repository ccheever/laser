        let module=o.prove.as_deref().unwrap_or("");
        let mut buf=vec![0;256+4*(module.len()+self.file.len())];
        let n=crate::dt_ffi::dt_receipt_command(self.file.as_bytes(),o.walks as u64,o.steps as u64,
            self.seed,o.confirm as u64,o.runner_only,o.types,o.prove.is_some(),module.as_bytes(),&mut buf).unwrap();
        buf.truncate(n as usize);
        assert_eq!(buf.len() as u64,n);
        let command=String::from_utf8(buf).unwrap();
