    fn validate(&self, words: &[u32]) -> Result<(), String> {
        use crate::ffi::*;
        let mut job=[0;2];
        let mut status=0;
        let mut child=None;
        let mut io_error=String::new();
        let mut stderr=Vec::new();
        loop {
            let op=gb_spirv_validate(&mut job,status).unwrap();
            status=0;
            let result=match op {
                1=>Command::new(&self.0)
                    .args(validator_args(false).split('\0'))
                    .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
                    .spawn().map(|c|child=Some(c)),
                2=>{
                    let mut stdin=child.as_mut().unwrap().stdin.take().unwrap();
                    words.chunks(16384).try_for_each(|block|{
                        let mut bytes=vec![0;block.len()*4];
                        assert!(gb_spirv_bytes(block,&mut bytes).unwrap());
                        stdin.write_all(&bytes)
                    })
                }
                3=>child.take().unwrap().wait_with_output().map(|out|{
                    if !out.status.success() {status=2;}
                    stderr=out.stderr;
                }),
                4=>return Ok(()),
                5..=8=>return Err(validator_error(op,if op==7 {&stderr} else {io_error.as_bytes()})),
                _=>unreachable!()
            };
            if let Err(e)=result {status=1;io_error=e.to_string();}
        }
    }
}

fn validator_args(probe:bool)->String {
    let mut dst=[0;64];
    let n=crate::ffi::gb_spirv_args(probe,&mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}

fn validator_error(op:u32, detail:&[u8])->String {
    let mut dst=vec![0;(128+3*detail.len()).min(u32::MAX as usize)];
    let n=crate::ffi::gb_validator_error(op,detail,&mut dst).unwrap();
    assert_ne!(n,u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
