fn try_acquire_slot(active: &Arc<AtomicUsize>) -> Option<ConnectionGuard> {
    active
        .try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
            let value = k::xcli_slot(n as u64).unwrap();
            (value != 0).then_some(value as usize)
        })
        .ok()?;
    Some(ConnectionGuard(active.clone()))
}
fn serve_loop(listener: TcpListener, port: u16, state: Arc<RwLock<ActiveState>>, stop: Stop) {
    let active = Arc::new(AtomicUsize::new(0));
    let mut fds = [
        PollFd::new(&listener, PollFlags::IN),
        PollFd::new(&stop, PollFlags::IN),
    ];
    let mut op = 0;
    let mut status = 0;
    let mut stopping = false;
    let mut stream = None;
    let mut guard = None;
    loop {
        op = k::xcli_listen(op, status, stopping).unwrap();
        status = 0;
        stopping = false;
        match op {
            1 => match poll(&mut fds, None) {
                Ok(_) => stopping = !fds[1].revents().is_empty(),
                Err(rustix::io::Errno::INTR) => status = 1,
                Err(_) => status = 2,
            },
            2 => match listener.accept() {
                Ok((s, _)) => stream = Some(s),
                Err(_) => status = 1,
            },
            3 => {
                let _ = stream.as_ref().unwrap().set_nonblocking(false);
            }
            4 => {
                guard = try_acquire_slot(&active);
                status = guard.is_none().into();
            }
            5 => {
                let mut s = stream.take().unwrap();
                let _ =
                    s.set_write_timeout(Some(Duration::from_millis(k::xcli_timeout(op).unwrap())));
                send_response(
                    &mut s,
                    503,
                    13,
                    dev_text(6, 0, 0, "", "").as_bytes(),
                    None,
                    false,
                );
            }
            6 => {
                let s = stream.take().unwrap();
                let claim = guard.take().unwrap();
                let state = state.clone();
                let _ = thread::Builder::new().spawn(move || {
                    let _held = claim;
                    handle_connection(s, port, &state);
                });
            }
            7 => thread::sleep(Duration::from_millis(k::xcli_timeout(op).unwrap())),
            _ => break,
        }
    }
}
