fn write_diagnostic(
    sink: BorrowedFd<'_>,
    message: Diagnostic,
    reopen: impl FnOnce(BorrowedFd<'_>) -> io::Result<File>,
) {
    let mut state = [0; 2];
    let mut reply = false;
    let mut message = Some(message);
    let mut writer = None;
    let mut pipe = None;
    let mut reopen = Some(reopen);
    loop {
        reply = match ash::ash_diagnostic(&mut state, reply).unwrap() {
            0 => return,
            1 => sockopt::socket_type(sink).is_ok(),
            2 => send(
                sink,
                message.take().unwrap().line().as_bytes(),
                SendFlags::DONTWAIT | SendFlags::NOSIGNAL,
            )
            .is_ok(),
            3 => {
                let Ok(pin) = pin_pipe(sink, |fd| fcntl_dupfd_cloexec(fd, 0)) else {
                    return;
                };
                pipe = Some(pin);
                // pin_pipe consumed operations 3 through 6.
                state[0] = 6;
                true
            }
            7 => {
                writer = reopen.take().unwrap()(pipe.as_ref().unwrap().as_fd()).ok();
                writer.is_some()
            }
            8 => {
                drop(pipe.take());
                true
            }
            9 => writer
                .as_mut()
                .unwrap()
                .write(message.take().unwrap().line().as_bytes())
                .is_ok(),
            10 => {
                drop(writer.take());
                true
            }
            _ => unreachable!(),
        }
    }
}

fn pin_pipe(
    sink: BorrowedFd<'_>,
    duplicate: impl FnOnce(BorrowedFd<'_>) -> rustix::io::Result<OwnedFd>,
) -> rustix::io::Result<OwnedFd> {
    let mut state = [3, 0];
    let mut duplicate = Some(duplicate);
    let mut pin = None;
    let mut op = 3;
    loop {
        let result = match op {
            3 => fcntl_getpipe_size(sink).map(|_| ()),
            4 => duplicate.take().unwrap()(sink).map(|fd| pin = Some(fd)),
            5 => fcntl_getpipe_size(pin.as_ref().unwrap()).map(|_| ()),
            6 => fcntl_getfl(pin.as_ref().unwrap()).and_then(|flags| {
                if ash::ash_pipe_access(
                    (flags & OFlags::ACCMODE).bits(),
                    OFlags::WRONLY.bits(),
                    OFlags::RDWR.bits(),
                )
                .unwrap()
                {
                    Ok(())
                } else {
                    Err(rustix::io::Errno::BADF)
                }
            }),
            _ => unreachable!(),
        };
        op = ash::ash_diagnostic(&mut state, result.is_ok()).unwrap();
        match op {
            0 | 8 => return Err(result.unwrap_err()),
            7 => return Ok(pin.unwrap()),
            _ => {}
        }
    }
}
