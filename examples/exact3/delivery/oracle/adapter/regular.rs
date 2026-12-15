            let mut op=0;
            let mut status=0;
            let mut error=None;
            let mut file=None;
            loop {
                op=delivery_k::collection::del_regular(op,status).unwrap();
                match op{
                    1=>match at::openat(&self.file,name.as_ref(),flags,Mode::empty()){
                        Ok(fd)=>file=Some(File::from(fd)),
                        Err(rustix::io::Errno::NOENT)=>status=1,
                        Err(e)=>{error=Some(io::Error::from(e));status=2;}
                    },
                    2=>match file.as_ref().unwrap().metadata(){
                        Ok(meta)=>status=u32::from(!meta.is_file()),
                        Err(e)=>{error=Some(e);status=2;}
                    },
                    3=>return Ok(file),
                    4=>return Ok(None),
                    5=>return Err(invalid("delivery file must be regular")),
                    6=>return Err(error.unwrap().into()),
                    _=>unreachable!()
                }
            }
