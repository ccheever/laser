        let mut data=Vec::new();
        let mut ends=Vec::new();
        for item in &self.flags {
            data.extend_from_slice(item.as_bytes());
            ends.push(u32::try_from(data.len()).unwrap());
        }
        crate::ffi::t262_lookup(&data,&ends,name.as_bytes()).unwrap() < ends.len() as u32
