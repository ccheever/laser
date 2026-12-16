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
                    let mut bytes=vec![0;words.len()*4];
                    assert!(gb_spirv_bytes(words,&mut bytes).unwrap());
                    child.as_mut().unwrap().stdin.take().unwrap().write_all(&bytes)
                }
                3=>child.take().unwrap().wait_with_output().map(|out|{
                    if !out.status.success() {status=2;}
                    stderr=out.stderr;
                }),
                4=>return Ok(()),
                5=>return Err(format!("cannot run spirv-val: {io_error}")),
                6=>return Err(format!("spirv-val: {io_error}")),
                7=>return Err(format!("spirv-val rejected the shader: {}",String::from_utf8_lossy(&stderr))),
                8=>return Err(format!("cannot send SPIR-V to spirv-val: {io_error}")),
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
