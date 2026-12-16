    #[cfg(test)]
    crate::test_environment::prepare(&mut command);
    use std::os::unix::process::{CommandExt, ExitStatusExt};
    let mut input = (merged as u64).to_le_bytes().to_vec();
    input.extend((lossy_utf8 as u64).to_le_bytes());
    let mut state = [0u64; 48];
    let mut bytes = vec![0;8192];
    let mut signals = None;
    let mut logs = [None::<std::fs::File>,None];
    let mut watch = None;
    let mut child = None::<Group>;
    let mut cmd = Some(command);
    let mut observer = Some(observe);
    let mut watcher = Some(start_watch);
    let mut reason = None;
    let mut failure = None;
    let mut start = Instant::now();
    let mut op = k::ffi::lo_process_step(0,2,&input,&mut state,&mut bytes,&[]).unwrap();
    while op != 0 {
        let s=&state;
        let mut r=[s[1],0,0,s[2],s[3],0];
        let log_error=|e|process_error(e,|| "open command log".into());
        let res=(||->Result<(),String>{
            match s[4] {
                100 => signals=Some(Interrupts::new().map_err(|e|process_error(e,||"monitor signals".into()))?),
                101|102 => logs[s[2] as usize-2]=Some(tempfile::tempfile().map_err(log_error)?),
                103|104 => {
                    let fd=logs[s[2] as usize-2].as_ref().unwrap().try_clone().map_err(log_error)?;
                    let c=cmd.as_mut().unwrap();
                    if s[4]==103 { c.stdin(Stdio::null()).stdout(fd); } else { c.stderr(fd); }
                }
                105 => start=Instant::now(),
                106|110|118 => r[1]=expired() as u64,
                107|111|117|128 => r[1]=signals.as_ref().unwrap().pending() as u64,
                108|112|116|129 => {
                    reason=stop();
                    r[1]=reason.is_some() as u64;
                }
                109 => {
                    watch=watcher.take().unwrap()()?;
                    r[1]=watch.is_some() as u64;
                }
                113 => {
                    let c=cmd.as_mut().unwrap();
                    c.process_group(watch.as_ref().map_or(0,Watch::pgid));
                    let _lock=spawn_lock();
                    let ch=c.spawn().map_err(|e|process_error(e,||format!("{c:?}")))?;
                    child=Some(Group(ch,true,watch.take(),#[cfg(test)] None));
                }
                114 => {
                    #[cfg(test)]
                    if let Some(dir)=std::env::var_os("EXACT_LOOP_FIXTURE_GROUPS") {
                        let group=child.as_mut().unwrap();
                        let path=std::path::PathBuf::from(dir).join(group.pgid().to_string());
                        std::fs::File::create(&path).map_err(log_error)?;
                        group.3=Some(path);
                    }
                }
                115|146 => drop(cmd.take()),
                119 => r[1]=exited(&mut child.as_mut().unwrap().0)? as u64,
                120 => std::thread::sleep(Duration::from_millis(s[6])),
                121|140 => unsafe { libc::kill(-child.as_ref().unwrap().pgid(),libc::SIGKILL); },
                122 => {
                    let ch=child.as_mut().unwrap();
                    let mut status=0;
                    let mut usage:libc::rusage=unsafe {std::mem::zeroed()};
                    if unsafe {libc::wait4(ch.0.id() as i32,&mut status,0,&mut usage)}<0 {
                        return Err(format!("wait4: {}",std::io::Error::last_os_error()));
                    }
                    ch.1=false;
                    r[1]=std::process::ExitStatus::from_raw(status).code().unwrap_or(-1) as u32 as u64;
                    r[5]=lo_usage(usage.ru_utime.tv_sec as u64,usage.ru_utime.tv_usec as u64,
                        usage.ru_stime.tv_sec as u64,usage.ru_stime.tv_usec as u64);
                }
                123 => logs[s[2] as usize-2].as_mut().unwrap().rewind().map_err(|e|e.to_string())?,
                124 => {
                    let dst=&mut bytes[(s[34]+s[9]) as usize..][..s[10] as usize];
                    match logs[s[2] as usize-2].as_mut().unwrap().read(dst) {
                        Ok(n)=>r[5]=n as u64,
                        Err(e) if e.kind()==std::io::ErrorKind::Interrupted=>r[2]=4,
                        Err(e)=>return Err(e.to_string()),
                    }
                }
                125 => {
                    let end=(s[34]+s[6]) as usize;
                    bytes.try_reserve(end-bytes.len()).map_err(|e|e.to_string())?;
                    bytes.resize(end,0);
                }
                130 => observer.take().unwrap()(&bytes[..s[8] as usize]),
                132 => r[1]=start.elapsed().as_millis() as u64,
                141 => {
                    let group=child.as_mut().unwrap();
                    let _=group.0.wait();
                    group.1=false;
                }
                142 => { drop(watch.take()); drop(child.take()); }
                143|144 => drop(logs[s[2] as usize-2].take()),
                145 => drop(signals.take()),
                _ => unreachable!("request {}",s[4]),
            }
            Ok(())
        })();
        if let Err(msg)=res {
            r[2]=200;
            failure=Some(msg);
        }
        let start=state[34] as usize;
        op=k::ffi::lo_process_step(1,2,&input,&mut state,&mut bytes[start..],&r).unwrap();
    }
    if state[11]!=0 {
        return Err(match state[15] {
            code @ (106|107|117|131)=>lo_failure(code),
            108=>reason.unwrap(),
            _=>failure.unwrap_or_else(||"command output exceeds the byte limit".into()),
        });
    }
    bytes.truncate(state[12] as usize);
    if state[32]!=0 {
        let mut converted=Vec::with_capacity(bytes.len());
        let mut rest=bytes.as_slice();
        while !rest.is_empty() {
            let loan=&rest[..rest.len().min(8192)];
            let n=k::ffi::lo_process_log_prefix(loan,loan.len()==rest.len()).unwrap() as usize;
            assert!(n>0);
            let start=converted.len();
            converted.resize(start+3*n,0);
            let size=k::ffi::lo_process_lossy(&loan[..n],&mut converted[start..]).unwrap() as usize;
            converted.truncate(start+size);
            rest=&rest[n..];
        }
        bytes=converted;
    }
    Ok(Output {success:state[33]!=0,timed_out:state[26]!=0,
        code:(state[27]!=u32::MAX as u64).then_some(state[27] as i32),
        log:String::from_utf8(bytes).unwrap(),elapsed_ms:state[29],cpu_ms:state[28]})
