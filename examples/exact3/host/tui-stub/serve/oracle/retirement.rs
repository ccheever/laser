fn context() -> (ServeJsContext, tokio_mpsc::UnboundedReceiver<RuntimeCmd>) {
    let (rt_tx, rt_rx) = tokio_mpsc::unbounded_channel();
    let (event_tx, event_rx) = mpsc::channel();
    let ctx = ServeJsContext {
        runtime: Some(LazyTokioRuntime {
            cmd_tx: rt_tx,
            join: None,
        }),
        event_tx,
        event_rx,
        wake_tx: mpsc::channel().0,
        next_server_id: 1,
        next_ws_id: 1,
        next_req_id: Arc::default(),
        active_gen: 0,
        staging: false,
        servers: HashMap::new(),
        sockets: HashMap::new(),
        pending_reqs: HashMap::new(),
        r_handler_resolve: 0,
        r_handler_reject: 0,
        r_body_resolve: 0,
        r_body_reject: 0,
        r_header_collect: 0,
        r_server_stop: 0,
        r_ws_send: 0,
        r_ws_close: 0,
        collected_headers: vec![],
    };
    (ctx, rt_rx)
}

// The two implementations use the same Rust handles and channel types.
// Channel reads and retained IDs are observable after each command.
fn trace(stock: bool) -> Vec<String> {
    let mut vm = Vm::new(ibex_vm::VmConfig {
        lockdown: false,
        ..Default::default()
    })
    .unwrap();
    let mut signals = vec![];
    let mut outbound = vec![];
    let mut replies = vec![];
    let (mut ctx, mut rt_rx) = context();
    for (id, generation) in [(0, 7), (1, 7), (9, 8), (u64::MAX, 10)] {
        let (shutdown_tx, rx) = watch::channel(false);
        signals.push(rx);
        ctx.servers.insert(
            id,
            ActiveServer {
                reload_gen: generation,
                handler_root: vm.pin_host_root(JsValue::from_f64(100.0), 0),
                shutdown_tx,
                budget: Arc::default(),
                max_buffered_bytes: 4096,
            },
        );
    }
    for id in 1..=24 {
        let server_id = [0, 1, 9, u64::MAX, 55, 66][id as usize % 6];
        let (tx, rx) = tokio_mpsc::unbounded_channel();
        outbound.push(rx);
        ctx.sockets.insert(
            id,
            ActiveSocket {
                server_id,
                socket_root: vm.pin_host_root(JsValue::from_f64(id as f64), 0),
                outbound_tx: (id % 4 != 0).then_some(tx),
                outbound_bytes: None,
                max_outbound_bytes: 0,
                latest_slot: None,
            },
        );
        let (tx, rx) = oneshot::channel();
        replies.push(rx);
        ctx.pending_reqs.insert(
            id + 100,
            PendingRequest {
                server_id,
                remote_addr: String::new(),
                ws_key: None,
                reply_tx: Some(tx),
                pending_upgrade: None,
                pending_status: 0,
                pending_headers: vec![],
            },
        );
    }
    SERVE_CTX.with(|c| *c.borrow_mut() = Some(ctx));
    let mut observations = vec![];
    for (mode, key) in [
        (1, 100),
        (1, 7),
        (1, 7),
        (0, 55),
        (0, 9),
        (0, 9),
        (2, 0),
        (2, 0),
        (1, 8),
        (0, 42),
    ] {
        match (stock, mode) {
            (true, 0) => stock::stop_server(&mut vm, key),
            (false, 0) => stop_server(&mut vm, key),
            (true, 1) => stock::dispose_serve_for_gen(&mut vm, key),
            (false, 1) => dispose_serve_for_gen(&mut vm, key),
            (true, _) => stock::clear_serve_tui_api(&mut vm),
            (false, _) => clear_serve_tui_api(&mut vm),
        }
        let keys = SERVE_CTX.with(|cell| {
            cell.borrow().as_ref().map(|ctx| {
                let mut v = Vec::new();
                for (&k, s) in &ctx.servers {
                    assert!(vm.read_host_root(&s.handler_root).is_some());
                    v.push((0, k));
                }
                for (&k, s) in &ctx.sockets {
                    assert_eq!(
                        vm.read_host_root(&s.socket_root).unwrap().as_f64(),
                        Some(k as f64)
                    );
                    v.push((1, k));
                }
                v.extend(ctx.pending_reqs.keys().map(|&k| (2, k)));
                v.sort_unstable();
                v
            })
        });
        observations.push(format!("{keys:?}"));
        for rx in &signals {
            observations.push(format!("{} {:?}", *rx.borrow(), rx.has_changed()));
        }
        for rx in &mut outbound {
            observations.push(match rx.try_recv() {
                Ok(WsOutbound::Close(code, text)) => format!("{code} {text}"),
                Ok(_) => panic!("unexpected outbound payload"),
                Err(err) => format!("{err:?}"),
            });
        }
        for rx in &mut replies {
            observations.push(format!("{:?}", rx.try_recv().err().unwrap()));
        }
        observations.push(format!(
            "{}",
            matches!(rt_rx.try_recv(), Ok(RuntimeCmd::Shutdown))
        ));
    }
    SERVE_CTX.with(|cell| drop(cell.borrow_mut().take()));
    observations
}

fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        match mode.as_str() {
            "vectors" => print!("{}", deliveries(true, 1).0),
            "rust" | "control" | "k" => {
                let (_, _, ns, checksum) = deliveries(mode != "k", 1000);
                println!("{ns} {checksum}");
            }
            _ => panic!("unknown mode"),
        }
        return;
    }
    let (_, original, _, _) = deliveries(true, 1);
    let (_, adapted, _, _) = deliveries(false, 1);
    assert_eq!(original.len(), 30);
    assert_eq!(original, adapted);
    // All admission outcomes run in isolation from the listener.
    for flags in 0..16 {
        let serve = match flags & 3 {
            1 | 3 => Err("tui.serve() cannot bind sockets during hot-reload staging".to_owned()),
            0 => Err("tui.serve requires a fetch handler function".to_owned()),
            _ => Ok(()),
        };
        let upgrade = if flags & 1 == 0 {
            Err("request is no longer pending".to_owned())
        } else if flags & 2 == 0 {
            Err("request is not a valid RFC 6455 WebSocket upgrade".to_owned())
        } else if flags & 4 != 0 {
            Err("upgradeWebSocket already called for this request".to_owned())
        } else if flags & 8 == 0 {
            Err("server was stopped".to_owned())
        } else {
            Ok(())
        };
        assert_eq!(serve, admit(false, flags));
        assert_eq!(upgrade, admit(true, flags));
    }
    let stock = trace(true);
    assert_eq!(stock, trace(false));
    println!("{} {} {}", stock.len(), 32, original.len());
}
