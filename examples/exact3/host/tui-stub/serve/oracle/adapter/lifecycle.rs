fn admit(upgrade: bool, flags: u32) -> Result<(), String> {
    let mut dst = [0; 128];
    let len = crate::tui_abi::ffi::tui_serve_admit(upgrade, flags, &mut dst).unwrap() as usize;
    if len == 0 {
        return Ok(());
    }
    Err(std::str::from_utf8(&dst[..len]).unwrap().into())
}

fn stop_server(vm: &mut Vm, server_id: u64) {
    retire(vm, 0, server_id);
}
pub fn dispose_serve_for_gen(vm: &mut Vm, reload_gen: u64) {
    retire(vm, 1, reload_gen);
}
pub fn clear_serve_tui_api(vm: &mut Vm) {
    retire(vm, 2, 0);
}

fn retire(vm: &mut Vm, mode: u32, target: u64) {
    SERVE_CTX.with(|cell| {
        let plan = {
            let b = cell.borrow();
            let Some(ctx) = b.as_ref() else { return };
            let servers: Vec<_> = ctx
                .servers
                .iter()
                .flat_map(|(&k, s)| [k, s.reload_gen])
                .collect();
            let sockets: Vec<_> = ctx
                .sockets
                .iter()
                .flat_map(|(&k, s)| [k, s.server_id, u64::from(s.outbound_tx.is_some())])
                .collect();
            let requests: Vec<_> = ctx
                .pending_reqs
                .iter()
                .flat_map(|(&k, r)| [k, r.server_id])
                .collect();
            let mut out = vec![0; 6 + 2 * servers.len() + 2 * ctx.sockets.len() + requests.len()];
            let n = crate::tui_abi::ffi::tui_serve_retire(
                mode, target, &servers, &sockets, &requests, &mut out,
            )
            .unwrap() as usize;
            assert!(n <= out.len() && n % 2 == 0);
            out.truncate(n);
            out
        };
        let mut detached = None;
        let mut roots = Vec::new();
        for action in plan.chunks_exact(2) {
            let id = action[1];
            match action[0] {
                1 => detached = cell.borrow_mut().as_mut().unwrap().servers.remove(&id),
                2 | 3 => {
                    let s = cell
                        .borrow_mut()
                        .as_mut()
                        .unwrap()
                        .sockets
                        .remove(&id)
                        .unwrap();
                    if action[0] == 3 {
                        let _ = s
                            .outbound_tx
                            .unwrap()
                            .send(WsOutbound::Close(1001, "server stopped".into()));
                    }
                    roots.push(s.socket_root);
                }
                4 => {
                    cell.borrow_mut().as_mut().unwrap().pending_reqs.remove(&id);
                }
                5 => {
                    if let Some(server) = detached.take() {
                        let _ = server.shutdown_tx.send(true);
                        vm.unpin_host_root(server.handler_root);
                    }
                    for root in roots.drain(..) {
                        vm.unpin_host_root(root);
                    }
                }
                6 => {
                    let mut ctx = cell.borrow_mut().take().unwrap();
                    if let Some(mut runtime) = ctx.runtime.take() {
                        runtime.shutdown();
                    }
                    roots.extend(ctx.sockets.drain().map(|(_, s)| s.socket_root));
                    drop(ctx);
                    for root in roots.drain(..) {
                        vm.unpin_host_root(root);
                    }
                }
                _ => unreachable!(),
            }
        }
    });
}
