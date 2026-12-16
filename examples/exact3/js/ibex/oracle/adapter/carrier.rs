fn invoke_bytes() {
    let mut count = [self.retire_replacements as u64];
    let mut source = None;
    let mut replaced = false;
    let mut fault = None;
    let mut reply = None;
    let mut step = 0;
    let mut ok = true;
    loop {
        step = crate::k::ibx_invoke(&mut count, step, ok, replaced).unwrap();
        match step {
            1 => {
                source = self.sources.get(source_name);
                ok = source.is_some();
            }
            2 => {
                fault = crate::wire::validate_plan_args_bytes(
                    args_bytes,
                    &self.plan,
                    &source.unwrap().params,
                )
                .err();
                ok = fault.is_none();
            }
            3 => replaced = self.engine.replace_retired_runtime(),
            4 => {
                self.retire_replacements = count[0] as usize;
                match self.engine.exec_rooted(
                    &self.bytecode,
                    source_name,
                    crate::ArgsInput::ValidatedBytes(args_bytes),
                    Some(&source.unwrap().signature),
                    |_| Ok(Vec::new()),
                    None,
                ) {
                    Ok(result) => reply = Some(result.value_bytes),
                    Err(err) => {
                        fault = Some(err);
                        ok = false;
                    }
                }
            }
            5 => return Ok((reply.unwrap(), replaced)),
            6 => {
                return Err(RuntimeFault::UnknownExport {
                    name: source_name.into(),
                })
            }
            7 => return Err(fault.unwrap()),
            8 => {
                // Checked Rust exits here with the same observable state.
                // Otherwise K receives the completion and wraps the counter.
                let _ = self.retire_replacements + 1;
            }
            _ => unreachable!(),
        }
    }
}
fn start() {
    let (send, recv) = mpsc::channel::<WorkerRequest>();
    let (ready_tx, ready_rx) = mpsc::sync_channel(1);
    let thread = thread::Builder::new()
        .name(thread_name.into())
        .spawn(move || {
            let mut carrier = IbexAppCarrier::from_bytes(&plan_bytes, ibc_bytes, config);
            let _ = ready_tx.send(carrier.as_ref().map(|_| ()).map_err(Clone::clone));
            let mut item = None;
            let mut answer = None;
            let mut ok = carrier.is_ok();
            let mut done = 0;
            loop {
                done = crate::k::ibx_worker(done, ok).unwrap();
                match done {
                    0 => return,
                    1 => {
                        item = recv.recv().ok();
                        ok = item.is_some();
                    }
                    2 => {
                        let (source, args, _) = item.as_ref().unwrap();
                        answer = Some(carrier.as_mut().unwrap().call_reply(source, args));
                    }
                    3 => ok = item.take().unwrap().2.send(answer.take().unwrap()).is_ok(),
                    _ => unreachable!(),
                }
            }
        })
        .map_err(|e| format!("start ibex worker: {e}"))?;
    let ready = ready_rx
        .recv()
        .unwrap_or_else(|_| Err("ibex worker exited during startup".to_owned()));
    match crate::k::ibx_worker(7, ready.is_ok()).unwrap() {
        8 => Ok(Self {
            send: Some(send),
            thread: Some(thread),
        }),
        10 => {
            let _ = thread.join();
            Err(ready.unwrap_err())
        }
        _ => unreachable!(),
    }
}
fn call() {
    let (tx, rx) = mpsc::sync_channel(1);
    let ok = self
        .send
        .as_ref()
        .is_some_and(|s| s.send((source, args, tx)).is_ok());
    if crate::k::ibx_worker(4, ok).unwrap() == 5 {
        let reply = rx.recv();
        if crate::k::ibx_worker(5, reply.is_ok()).unwrap() == 6 {
            return reply.unwrap();
        }
    }
    Reply::Called(Err(CallFailure {
        kind: CallFailureKind::Unavailable,
        message: "ibex carrier worker closed".into(),
    }))
}
fn drop() {
    drop(self.send.take());
    if crate::k::ibx_worker(9, true).unwrap() == 10 {
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}
