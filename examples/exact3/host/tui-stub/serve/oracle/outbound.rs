// Exercise the original handlers and the adapter without a listener.
// Handle indices survive allocations during the send and close calls.
struct OutboundCase {
    closing: bool,
    arg: Option<usize>,
    reason: Option<usize>,
    binary: bool,
    size: usize,
    sender: bool,
    counted: bool,
    used: usize,
    limit: usize,
    disconnected: bool,
}

fn outbound_cases(vm: &mut Vm) -> Vec<OutboundCase> {
    let mut cases = Vec::new();
    let max = usize::MAX;
    for (binary, size, used, limit, sender, counted, disconnected) in [
        (false, 0, 0, 0, true, true, false),
        (false, 3, 5, 8, true, true, false),
        (false, 3, 6, 8, true, true, false),
        (false, 3, 0, 2, true, true, false),
        (false, 3, 0, 8, false, true, false),
        (false, 3, 0, 8, true, false, false),
        (false, 3, 0, 8, false, false, false),
        (false, 3, 1, 8, true, true, true),
        (false, 9, 0, 9, true, true, false),
        (true, 0, 8, 8, true, true, false),
        (true, 0, 9, 8, true, true, false),
        (true, 3, 0, 3, true, true, false),
        (true, 3, 0, 2, true, true, false),
        (true, 3, max - 1, max, true, true, false),
        (true, 3, max - 1, max - 1, true, true, false),
        (true, 3, 3, 9, true, true, false),
    ] {
        let data = if binary {
            Some(helpers::alloc_u8_array(vm, vec![0, 255, 7][..size].to_vec()).unwrap())
        } else if size == 9 {
            None // undefined
        } else {
            Some(helpers::alloc_str(vm, if size == 0 { "" } else { "λ!" }).unwrap())
        };
        cases.push(OutboundCase {
            closing: false,
            arg: data.map(|v| vm.push_root(v)),
            reason: None,
            binary,
            size,
            sender,
            counted,
            used,
            limit,
            disconnected,
        });
    }
    let text = helpers::alloc_str(vm, "bye\0λ").unwrap();
    let reason = vm.push_root(text);
    for (i, code) in [
        None,
        Some(f64::NAN),
        Some(f64::INFINITY),
        Some(f64::NEG_INFINITY),
        Some(999.99),
        Some(1000.0),
        Some(1000.99),
        Some(1001.0),
        Some(1001.75),
        Some(3000.0),
        Some(4999.0),
        Some(4999.01),
        Some(5000.0),
        Some(1002.0),
    ]
    .into_iter()
    .enumerate()
    {
        let arg = code.map(|n| vm.push_root(JsValue::from_f64(n)));
        let reason = match i {
            0 => None,
            1 => Some(vm.push_root(JsValue::NULL)),
            2 => Some(vm.push_root(JsValue::UNDEFINED)),
            3 => Some(vm.push_root(JsValue::from_f64(14.0))),
            _ => Some(reason),
        };
        cases.push(OutboundCase {
            closing: true,
            arg,
            reason,
            binary: false,
            size: 0,
            sender: i != 13,
            counted: i % 2 == 0,
            used: 7,
            limit: 0,
            disconnected: false,
        });
    }
    cases
}

#[derive(Debug, PartialEq)]
struct Delivery {
    result: u32,
    bytes: Vec<u8>,
    charged: usize,
}

fn deliveries(stock: bool, repeat: usize) -> (String, Vec<Delivery>, u128, u64) {
    let mut vm = Vm::new(ibex_vm::VmConfig {
        lockdown: false,
        ..Default::default()
    })
    .unwrap();
    let ctor = vm.get_global("Array");
    let value = helpers::construct_via_reflect(&mut vm, ctor, &[]).unwrap();
    let this = vm.push_root(value);
    helpers::set_prop(&mut vm, this, "__ws_id", JsValue::from_f64(17.0)).unwrap();
    let cases = outbound_cases(&mut vm);
    let (ctx, _shutdown) = context();
    SERVE_CTX.with(|c| *c.borrow_mut() = Some(ctx));
    let mut rows = Vec::new();
    let mut vectors = String::from("pub fn test_tui_serve_outbound_vectors() -> bool:\n");
    let mut checksum = 0u64;
    let start = std::time::Instant::now();
    for _ in 0..repeat {
        for case in &cases {
            let (tx, rx) = tokio_mpsc::unbounded_channel();
            let mut receiver = (!case.disconnected).then_some(rx);
            let counter = Arc::new(AtomicUsize::new(case.used));
            let socket = ActiveSocket {
                server_id: 1,
                socket_root: vm.pin_host_root(vm.root_at(this), 0),
                outbound_tx: case.sender.then_some(tx),
                outbound_bytes: case.counted.then(|| counter.clone()),
                max_outbound_bytes: case.limit,
                latest_slot: None,
            };
            SERVE_CTX.with(|c| c.borrow_mut().as_mut().unwrap().sockets.insert(17, socket));
            let args: Vec<_> = [case.arg, case.reason]
                .into_iter()
                .flatten()
                .map(|r| vm.root_at(r))
                .collect();
            let handle = match (stock, case.closing) {
                (true, false) => stock::handle_op_ws_send,
                (true, true) => stock::handle_op_ws_close,
                (false, false) => handle_op_ws_send,
                (false, true) => handle_op_ws_close,
            };
            let obj = vm.root_at(this);
            let result = handle(&mut vm, obj, &args).unwrap();
            assert!(result.is_undefined());
            let (result, bytes) = match receiver.as_mut().and_then(|r| r.try_recv().ok()) {
                Some(WsOutbound::Text(s)) => (1, s.into_bytes()),
                Some(WsOutbound::Binary(b)) => (2, b),
                Some(WsOutbound::Close(code, s)) => (code as u32, s.into_bytes()),
                None => (0, vec![]),
            };
            if let Some(rx) = receiver.as_mut() {
                assert!(rx.try_recv().is_err());
            }
            let charged = counter.load(Ordering::Relaxed);
            let removed = SERVE_CTX.with(|c| {
                c.borrow_mut()
                    .as_mut()
                    .unwrap()
                    .sockets
                    .remove(&17)
                    .unwrap()
            });
            vm.unpin_host_root(removed.socket_root);
            checksum = checksum.rotate_left(7) ^ charged as u64 ^ (result as u64).rotate_left(21);
            for &b in &bytes {
                checksum = checksum.wrapping_mul(31).wrapping_add(b as u64);
            }
            if repeat == 1 {
                // A disconnected receiver loses the message. Compare the retained
                // charge in the live test, without inferring an action from it.
                if !case.disconnected {
                    let bits = if case.closing {
                        args.first()
                            .and_then(|x| x.as_f64())
                            .unwrap_or(f64::NAN)
                            .to_bits()
                    } else {
                        0
                    };
                    vectors.push_str(&format!("\tif tui_serve_outbound(closing: {},binary: {},sender: {},counted: {},code: f64_from_bits(0x{bits:016x}),size: {},used: {},limit: {},maximum: {})!={result}: return false\n", case.closing, case.binary, case.sender, case.counted, case.size, case.used, case.limit, usize::MAX));
                }
                rows.push(Delivery {
                    result,
                    bytes,
                    charged,
                });
            }
        }
    }
    let ns = start.elapsed().as_nanos();
    vectors.push_str("\treturn true\n");
    SERVE_CTX.with(|c| drop(c.borrow_mut().take()));
    vm.pop_roots(this);
    (vectors, rows, ns, checksum)
}
