    pub fn key(text: &str, workspace: Option<&Path>) -> Option<String> {
        let mut n=text.len().max(16);
        let path=workspace.map_or(&b""[..],|p|p.as_os_str().as_encoded_bytes());
        loop {
            let mut dst=vec![0;n];
            let size=art_abi::lo_artifacts_key(text.as_bytes(),path,workspace.is_some(),
                &mut vec![0;n],&mut vec![0;n],&mut dst).unwrap();
            if size==0 {return None}
            if size==u32::MAX {n=evidence::grow(n);continue}
            dst.truncate(size as usize);
            return Some(String::from_utf8(dst).unwrap());
        }
    }
