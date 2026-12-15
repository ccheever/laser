        if !output.status.success(){
            let text=String::from_utf8_lossy(&output.stderr);
            let mut dst=vec![0;crate::extent(text.len(),1,64)?];
            let n=ffi::ec_stderr(text.as_bytes(),&mut dst).unwrap();
            dst.truncate(n as usize);
            return Err(String::from_utf8(dst).unwrap())
        }
        for line in String::from_utf8_lossy(&output.stdout).lines(){
            let n=line.len();
            let cap=crate::extent(n,4,4)?;
            let mut dst=vec![0;n];
            let pos=ffi::ec_artifact(line.as_bytes(),&mut vec![0;n],&mut vec![0;cap],&mut dst).unwrap();
            if pos!=u32::MAX{
                dst.truncate(pos as _);
                return Ok(PathBuf::from(String::from_utf8(dst).unwrap()))
            }
        }
        Err("Cargo did not report the exact-carrier executable".into())
    })
}
