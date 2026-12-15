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
    left=body.index('pub(crate) struct BlockingEnvironment')
    right=body.index('    pub(crate) fn shell(',left)
    body=body[:left]+Path('oracle/adapter/environment.rs').read_text()+body[right:]
    left=body.index('pub(crate) struct Interrupts(')
    right=body.index('/// Set in every hourly',left)
    body=body[:left]+Path('oracle/adapter/subscription.rs').read_text()+'\n'+body[right:]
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
