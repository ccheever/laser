    pub fn close(&mut self, file: &File, io: &mut Names, logical: u64) -> io::Result<()> {
        let mut replies=Vec::new();
        let mut floor=None;
        let mut failure=None;
        loop {
            let op=crate::fh_calls::fh_log_close(&replies);
            match op {
                0=>return Ok(()),
                9=>return Err(failure.unwrap()),
                _=>{}
            }
            let effect=(|| -> io::Result<bool> {
                match op {
                    1=>return Ok(self.stream.open()),
                    2=>{io.arm();self.cover(file,io)?;}
                    3|7=>io.barrier(file)?,
                    4=>self.settled(),
                    5=>{floor=self.stream.close(logical);return Ok(floor.is_some());}
                    6=>{let (at,bytes)=floor.take().unwrap();io.arm();self.put(file,io,at,bytes)?;}
                    8=>self.floored(),
                    _=>unreachable!()
                }
                Ok(false)
            })();
            replies.push(match effect {
                Ok(bit)=>u8::from(bit),
                Err(err)=>{failure=Some(err);2}
            });
        }
    }
