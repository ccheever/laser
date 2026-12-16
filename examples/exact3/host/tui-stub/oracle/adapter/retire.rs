type Log = Mutex<Vec<(bool, String)>>;

fn retirement_message(task: u32) -> String {
    let mut dst = [0; 64];
    let n = ffi::tui_retire_message(task, &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}

// A detached root stays owned by the frame until K asks to unpin it.
// Never keep a RefCell loan across a reentrant operation.
fn retire(
    vm: &mut Vm,
    task: u32,
    key: u64,
    status: Option<&ReloadStatus>,
    result: Option<&ReloadResult>,
    logs: Option<&Log>,
) {
    let mut roots = vec![].into_iter();
    let mut commits = vec![].into_iter();
    let mut indices = vec![].into_iter();
    let mut timers = vec![].into_iter();
    let mut root = None;
    let (mut object, mut listeners, mut arg, mut r_cb) = (0, 0, 0, 0);
    let mut cursor = 0;
    let mut end = 0;
    let mut cb = JsValue::UNDEFINED;
    let mut value = JsValue::UNDEFINED;
    let mut exception = JsValue::UNDEFINED;
    let mut interval = false;
    let (mut step, mut ready) = (0, true);
    loop {
        step = ffi::tui_retire(task, step, ready).unwrap();
        ready = true;
        match step {
            0 => return,
            11 => HOT_CTX.with(|c| {
                if let Some(ctx) = c.borrow_mut().as_mut() {
                    roots = ctx.on_commits.take(key).into_iter();
                }
            }),
            12 => HOT_CTX.with(|c| {
                if let Some(ctx) = c.borrow_mut().as_mut() {
                    roots = ctx.disposers.take(key).into_iter();
                    commits = ctx.on_commits.take(key).into_iter();
                    indices = ctx.status_listener_gens.take(key).into_iter();
                    listeners = ctx.r_status_listeners;
                }
            }),
            13 => {
                ready = HOT_CTX.with(|c| {
                    let mut b = c.borrow_mut();
                    let Some(ctx) = b.as_mut() else { return false };
                    ctx.step(4, key);
                    ctx.status.deliver(status.unwrap());
                    object = ctx.r_hot_obj;
                    listeners = ctx.r_status_listeners;
                    true
                })
            }
            14 => HOT_CTX.with(|c| {
                if let Some(ctx) = c.borrow_mut().as_mut() {
                    timers = ctx.staging_timers.take(0).into_iter();
                }
            }),
            15 => {
                root = HOT_CTX.with(|c| c.borrow_mut().as_mut()?.pending_promises.take(key).pop());
                ready = root.is_some();
            }
            16 => {
                ready =
                    set_prop(vm, object, &vm_text(17, ""), JsValue::from_f64(key as f64)).is_ok()
            }
            17 => match build_status_obj(vm, status.unwrap()) {
                Ok(v) => arg = vm.push_root(v),
                Err(_) => ready = false,
            },
            18 => match vm.root_at(listeners).as_ptr() {
                Some(p) => {
                    end = array_len(vm, p);
                    ready = cursor < end;
                }
                None => ready = false,
            },
            21 => {
                root = roots.next();
                ready = root.is_some();
            }
            22 => match commits.next() {
                Some(h) => {
                    vm.unpin_host_root(h);
                }
                None => ready = false,
            },
            23 => match indices
                .next()
                .and_then(|i| vm.root_at(listeners).as_ptr().map(|p| (i, p)))
            {
                Some((i, ptr)) => {
                    let _ = array_delete(vm, ptr, i);
                }
                None => ready = false,
            },
            24 => {
                cb = vm
                    .read_host_root(root.as_ref().unwrap())
                    .unwrap_or(JsValue::UNDEFINED);
                ready = cb.is_object();
            }
            25 => ready = cursor < end,
            26 => {
                if let Some(ptr) = vm.root_at(listeners).as_ptr() {
                    cb = array_get(vm, ptr, cursor);
                    cursor += 1;
                    ready = cb.is_object();
                } else {
                    cursor = end;
                    ready = false;
                }
            }
            27 | 28 => {
                r_cb = vm.push_root(cb);
                let mut argv = [JsValue::UNDEFINED];
                let args: &[JsValue] = if step == 28 {
                    argv[0] = vm.root_at(arg);
                    &argv
                } else {
                    &[]
                };
                if let Err(e) = vm.call_value(vm.root_at(r_cb), JsValue::UNDEFINED, args) {
                    exception = e;
                    ready = false;
                }
            }
            29 => {
                let report = vm.inspect_thrown(exception);
                let label = retirement_message(task);
                logs.unwrap()
                    .lock()
                    .unwrap()
                    .push((true, vm_text(19, &(label + &report.format_with_stack()))));
            }
            30 => vm.pop_roots(r_cb),
            31 | 44 | 55 => {
                vm.unpin_host_root(root.take().unwrap());
            }
            32 | 54 => vm.pop_roots(arg),
            40 => match timers.next() {
                Some((flag, h)) => {
                    interval = flag;
                    root = Some(h);
                }
                None => ready = false,
            },
            41 => match vm.read_host_root(root.as_ref().unwrap()) {
                Some(v) => value = v,
                None => ready = false,
            },
            42 => {
                let handler = HOT_CTX.with(|c| {
                    let b = c.borrow();
                    let ctx = b.as_ref()?;
                    let h = match ffi::tui_hot_timer(true, interval).unwrap() {
                        1 => &ctx.orig_clear_timeout,
                        2 => &ctx.orig_clear_interval,
                        _ => return None,
                    };
                    vm.read_host_root(h.as_ref()?)
                });
                match handler {
                    Some(v) => cb = v,
                    None => ready = false,
                }
            }
            43 => ready = vm.call_value(cb, JsValue::UNDEFINED, &[value]).is_ok(),
            50 => {
                let p = vm
                    .read_host_root(root.as_ref().unwrap())
                    .unwrap_or(JsValue::UNDEFINED);
                ready = p.as_ptr().is_some();
                if ready {
                    arg = vm.push_root(p);
                }
            }
            51 => match build_result_obj(vm, result.unwrap()) {
                Ok(v) => value = v,
                Err(_) => ready = false,
            },
            52 => {
                let ptr = vm.root_at(arg).as_ptr().unwrap();
                let _ = resolve_promise(vm, ptr, value);
            }
            53 => logs
                .unwrap()
                .lock()
                .unwrap()
                .push((true, retirement_message(task))),
            _ => unreachable!(),
        }
    }
}

pub fn cancel_staging_timers(vm: &mut Vm) {
    retire(vm, 4, 0, None, None, None);
}
pub fn commit_staging_timers(vm: &mut Vm) {
    retire(vm, 5, 0, None, None, None);
}
pub fn dispose_hot_gen(vm: &mut Vm, generation: u64, logs: &Log) {
    retire(vm, 2, generation, None, None, Some(logs));
}
pub fn run_on_commit_for_gen(vm: &mut Vm, generation: u64, logs: &Log) {
    retire(vm, 1, generation, None, None, Some(logs));
}
pub fn dispatch_reload_status(vm: &mut Vm, status: ReloadStatus, logs: &Log) {
    retire(vm, 3, status.generation, Some(&status), None, Some(logs));
}
pub fn settle_reload_request(vm: &mut Vm, id: u64, result: &ReloadResult, logs: &Log) {
    retire(vm, 6, id, None, Some(result), Some(logs));
}
