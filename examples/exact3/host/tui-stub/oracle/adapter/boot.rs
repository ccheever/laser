fn boot_action(task: u32, last: u32, ready: bool) -> (u32, String) {
    let mut dst = [0; 64];
    let x = ffi::tui_boot(task, last, ready, &mut dst).unwrap();
    (
        x as u32,
        String::from_utf8(dst[..(x >> 32) as usize].to_vec()).unwrap(),
    )
}

pub fn install_hot_reload_api(
    vm: &mut Vm,
    enabled: bool,
    event_tx: Sender<WorkerReloadEvent>,
    wake: Arc<dyn Fn() + Send + Sync>,
    kernel_metrics: Arc<KernelMetricsRegistry>,
) -> Result<(), String> {
    let mut module = 0;
    let (mut r_state_bag, mut r_status_listeners, mut r_unsub_fn, mut r_hot_obj, mut tui) =
        (0, 0, 0, 0, 0);
    let mut global = JsValue::UNDEFINED;
    let (mut last, mut ready) = (0, true);
    loop {
        let (cmd, key) = boot_action(1, last, ready);
        last = cmd;
        ready = true;
        let proto = vm.roots.intrinsics.object_proto;
        match cmd {
            1 => {
                module =
                    register_named_external_native(vm, hot_module(0, &key), dispatch_hot_native)
            }
            2 => match alloc_object_with_proto(vm, proto, 8) {
                Ok(p) => r_state_bag = vm.push_root(JsValue::from_object(p)),
                Err(_) => ready = false,
            },
            3 => match alloc_array(vm, 0, ElementsKind::PackedValues) {
                Ok(p) => r_status_listeners = vm.push_root(JsValue::from_object(p)),
                Err(_) => ready = false,
            },
            4 => match alloc_external_native_fn(vm, &key, module, OP_HOT_UNSUB_STATUS) {
                Ok(p) => r_unsub_fn = vm.push_root(JsValue::from_object(p)),
                Err(_) => ready = false,
            },
            5 => match alloc_object_with_proto(vm, proto, ffi::tui_capacity(0).unwrap() as u16) {
                Ok(p) => r_hot_obj = vm.push_root(JsValue::from_object(p)),
                Err(_) => ready = false,
            },
            6 => {
                for (op, name) in fields(0, 0) {
                    let v = match op {
                        15 => JsValue::from_bool(enabled),
                        16 => JsValue::from_f64(0.0),
                        native => JsValue::from_object(
                            alloc_external_native_fn(vm, &name, module, native as u16)
                                .map_err(|_| format!("OOM allocating tui.hot.{name}"))?,
                        ),
                    };
                    set_prop(vm, r_hot_obj, &name, v)
                        .map_err(|_| format!("failed setting tui.hot.{name}"))?;
                }
            }
            7 => {
                let atom = vm.roots.atoms.intern(&key);
                let g = vm.roots.intrinsics.global_obj;
                global = get_prop_by_atom(vm, JsValue::from_object(g), atom);
                ready = global.is_object();
            }
            8 => tui = vm.push_root(global),
            9 => match alloc_object_with_proto(vm, proto, 4) {
                Ok(p) => tui = vm.push_root(JsValue::from_object(p)),
                Err(_) => ready = false,
            },
            10 => {
                let atom = vm.roots.atoms.intern(&key);
                let g = vm.roots.intrinsics.global_obj;
                ready = put_own_prop_unchecked(vm, g, atom, vm.root_at(tui)).is_ok();
            }
            11 => ready = set_prop(vm, tui, &key, vm.root_at(r_hot_obj)).is_ok(),
            12 => {
                vm.pop_roots(tui);
                HOT_CTX.with(|c| {
                    *c.borrow_mut() = Some(HotReloadCtx {
                        session: hot_init(enabled),
                        status: DeliveredStatus::install(enabled),
                        r_hot_obj,
                        r_state_bag,
                        r_status_listeners,
                        r_unsub_fn,
                        disposers: TuiRoots::new(6),
                        on_commits: TuiRoots::new(5),
                        status_listener_gens: TuiRoots::new(17),
                        pending_promises: TuiRoots::new(18),
                        staging_timers: TuiRoots::new(13),
                        orig_set_timeout: None,
                        orig_set_interval: None,
                        orig_clear_timeout: None,
                        orig_clear_interval: None,
                        event_tx,
                        wake,
                        kernel_metrics,
                    })
                });
                return Ok(());
            }
            99 => return Err(key),
            _ => unreachable!(),
        }
    }
}

#[cfg(feature = "dev-reload")]
pub fn install_staging_timer_guard(vm: &mut Vm) {
    let mut handles: [Option<HostRoot>; 4] = [None, None, None, None];
    let mut module = 0;
    let (mut last, mut ready) = (0, true);
    loop {
        let (cmd, key) = boot_action(2, last, ready);
        last = cmd;
        ready = true;
        let g = vm.roots.intrinsics.global_obj;
        match cmd {
            21..=24 => {
                let a = vm.roots.atoms.intern(&key);
                let v = get_prop_by_atom(vm, JsValue::from_object(g), a);
                handles[(cmd - 21) as usize] = v.is_object().then(|| vm.pin_host_root(v, 0));
            }
            25 => {
                module =
                    register_named_external_native(vm, hot_module(1, &key), dispatch_hot_native)
            }
            26 | 27 => ready = handles[(cmd - 26) as usize].is_some(),
            28 | 29 => {
                let op = [OP_WRAP_SET_TIMEOUT, OP_WRAP_SET_INTERVAL][(cmd - 28) as usize];
                if let Ok(f) = alloc_external_native_fn(vm, &key, module, op) {
                    let a = vm.roots.atoms.intern(&key);
                    let _ = put_own_prop_unchecked(vm, g, a, JsValue::from_object(f));
                }
            }
            30 => {
                HOT_CTX.with(|c| {
                    if let Some(ctx) = c.borrow_mut().as_mut() {
                        [
                            ctx.orig_set_timeout,
                            ctx.orig_set_interval,
                            ctx.orig_clear_timeout,
                            ctx.orig_clear_interval,
                        ] = handles;
                    }
                });
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub fn clear_hot_reload_api() {
    assert_eq!(boot_action(6, 0, true).0, 36);
    HOT_CTX.with(|c| *c.borrow_mut() = None);
}

fn publish_generation(vm: &mut Vm, task: u32, generation: u64, staging: bool) {
    let (mut last, mut ready) = (0, true);
    let mut root = 0;
    loop {
        let (cmd, key) = boot_action(task, last, ready);
        last = cmd;
        match cmd {
            0 => return,
            31..=33 => {
                ready = HOT_CTX.with(|c| {
                    let mut b = c.borrow_mut();
                    let Some(ctx) = b.as_mut() else { return false };
                    let publish = ctx.step(cmd - 30, generation);
                    ctx.status.edit(1, ctx.session[3]);
                    root = ctx.r_hot_obj;
                    publish == 1
                })
            }
            34 => ready = set_prop(vm, root, &key, JsValue::from_f64(generation as f64)).is_ok(),
            35 => {
                let g = vm.roots.intrinsics.global_obj;
                let a = vm.roots.atoms.intern(&key);
                let _ = put_own_prop_unchecked(vm, g, a, JsValue::from_bool(staging));
            }
            _ => unreachable!(),
        }
    }
}

pub fn set_hot_reload_staging(vm: &mut Vm, generation: u64, staging: bool) {
    publish_generation(vm, if staging { 3 } else { 4 }, generation, staging)
}

pub fn set_hot_reload_visible_generation(vm: &mut Vm, generation: u64) {
    publish_generation(vm, 5, generation, false)
}

fn hot_module(index: usize, name: &str) -> &'static str {
    static NAMES: [std::sync::OnceLock<String>; 2] = [const { std::sync::OnceLock::new() }; 2];
    let stable = NAMES[index].get_or_init(|| name.to_owned());
    assert_eq!(stable, name);
    stable
}
