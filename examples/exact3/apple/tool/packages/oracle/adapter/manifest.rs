        use super::bridge;
        let mut data=vec![];
        bridge::field(&mut data,ctx.triple);
        for dir in self.packages.values() {
            let abs=dir.canonicalize().map_err(|e|e.to_string())?;
            bridge::field(&mut data,dir.file_name().unwrap().to_str().unwrap());
            bridge::field(&mut data,abs.to_str().ok_or("Swift package path must be UTF-8")?);
        }
        let make=|dst:&mut [u8]|bridge::ffi::at_packages_sdk_build(&data,dst);
        let manifest=match make(&mut []).unwrap(){
            -1=>return Err("invalid Apple triple".into()),
            -2=>return Err("unsupported Apple target".into()),
            _=>bridge::text(make),
        };
