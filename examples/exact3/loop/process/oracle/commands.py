from pathlib import Path

def commands(body, replace):
    body=replace(body,'shell_command',r'''
    use std::os::unix::ffi::OsStrExt;
    let mut wire=vec![0;command.len()+32];
    let n=k::ffi::lo_process_shell(command.as_bytes(), &mut wire).unwrap();
    let mut argv=wire[..(n & 0x7fffffffffffffff) as usize].splitn(3,|x|*x==0).map(std::ffi::OsStr::from_bytes);
    let mut cmd=Command::new(argv.next().unwrap());
    cmd.arg(argv.next().unwrap());
    if n>>63!=0 {cmd.arg(command);} else {cmd.arg(argv.next().unwrap());}
    cmd.current_dir(root);
    cmd''')
    body=body.replace('let mut command = Command::new("sh");\n        command.args(["-c", check]).current_dir(root);',
        'let mut command = shell_command(root,check);')
    body=replace(body,'process_error',r'''
    let emfile=error.raw_os_error()==Some(libc::EMFILE);
    let mut limits:libc::rlimit=unsafe{std::mem::zeroed()};
    let available=emfile && unsafe{libc::getrlimit(libc::RLIMIT_NOFILE,&mut limits)}==0;
    let ctx=if emfile {String::new()} else {context()};
    let msg=error.to_string();
    let mut bytes=vec![0;128+ctx.len()+msg.len()];
    let n=k::ffi::lo_process_io_error(ctx.as_bytes(),msg.as_bytes(),emfile,available,
        limits.rlim_cur as u64,&mut bytes).unwrap();
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()''')
    left=body.index('        let pinned = if let Some(text)')
    right=body.index('        let mut args = vec!',left)
    body=body[:left]+r'''
        use std::os::unix::ffi::{OsStrExt,OsStringExt};
        let toml=crate::units::read(root,"rust-toolchain.toml")?;
        let is_toml=toml.is_some();
        let raw=if is_toml {toml} else {crate::units::read(root,"rust-toolchain")?};
        let mut pinned=None;
        if let Some(raw)=raw {
            let mut text=vec![0;raw.len()];
            let mut events=vec![0;(raw.len()+2)*16];
            let mut result=vec![0;raw.len()];
            let n=k::ffi::lo_process_channel(raw.as_bytes(),is_toml,&mut events,&mut text,&mut result).unwrap();
            if n == -2 { return Err("rust-toolchain.toml: declare toolchain.channel".into()); }
            if n<0 { return Err("rust-toolchain.toml: invalid TOML".into()); }
            result.truncate(n as usize);
            pinned=Some(String::from_utf8(result).unwrap());
        }
''' +body[right:]
    left=body.index('        let cargo = Path::new(cargo.trim());')
    right=body.index('        Ok(Self { path, toolchain })',left)
    body=body[:left]+r'''
        let inherited=std::env::var_os("PATH").unwrap_or_default();
        let mut bytes=vec![0;2*cargo.len()+inherited.len()+1];
        let word=k::ffi::lo_process_resolve(cargo.as_bytes(),inherited.as_bytes(),
            Path::new(cargo.trim()).is_file(),&mut bytes).unwrap();
        match word {
            0=>return Err("rustup which cargo did not resolve the pinned Cargo executable".into()),
            1=>return Err("rustup which cargo returned no toolchain directory".into()),
            2=>return Err("path segment contains separator `:`".into()),
            3=>return Err("path storage exhausted".into()),
            _=>{}
        }
        let n=(word>>32) as usize;
        let path=std::ffi::OsString::from_vec(bytes[..n].to_vec());
        let toolchain=std::ffi::OsString::from_vec(bytes[n..][..word as u32 as usize].to_vec());
''' +body[right:]
    left=body.index('    if output.timed_out {',body.index('fn capture_unless_utf8('))
    right=body.index('\n}',left)
    body=body[:left]+r'''
    let wire=args.join("\0");
    let mut text=vec![0;wire.len()+output.log.len()+80];
    let n=k::ffi::lo_process_capture_text(wire.as_bytes(),output.log.as_bytes(),output.success,
        output.timed_out,&mut text).unwrap();
    text.truncate(n as usize);
    let log=String::from_utf8(text).unwrap();
    if output.success {Ok(log)} else {Err(log)}''' +body[right:]
    return body
