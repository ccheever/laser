struct HotReloadCtx {
    session: [u64; 5],
    status: DeliveredStatus,
    r_hot_obj: usize,
    r_state_bag: usize,
    r_status_listeners: usize,
    r_unsub_fn: usize,
    disposers: TuiRoots<HostRoot>,
    on_commits: TuiRoots<HostRoot>,
    status_listener_gens: TuiRoots<usize>,
    pending_promises: TuiRoots<HostRoot>,
    orig_set_timeout: Option<HostRoot>,
    orig_set_interval: Option<HostRoot>,
    orig_clear_timeout: Option<HostRoot>,
    orig_clear_interval: Option<HostRoot>,
    staging_timers: TuiRoots<(bool, HostRoot)>,

    event_tx: Sender<WorkerReloadEvent>,
    wake: Arc<dyn Fn() + Send + Sync>,
    kernel_metrics: Arc<KernelMetricsRegistry>,
}

thread_local! {
    static HOT_CTX: RefCell<Option<HotReloadCtx>> = const { RefCell::new(None) };
}

fn make_err(vm: &mut Vm, msg: &str) -> JsValue {
    let proto = vm.roots.intrinsics.error_proto;
    make_error_with_proto(vm, proto, "Error", msg)
}

fn alloc_str(vm: &mut Vm, s: &str) -> Result<JsValue, JsValue> {
    vm.alloc_str(s)
        .map(JsValue::from_string)
        .map_err(|_| make_err(vm, &vm_text(1, "")))
}

fn set_prop(vm: &mut Vm, obj_root: usize, key: &str, val: JsValue) -> Result<(), JsValue> {
    let r_val = vm.push_root(val);
    let atom = vm.roots.atoms.intern(key);
    let ptr = vm.root_at(obj_root).as_ptr().unwrap();
    let v = vm.root_at(r_val);
    let res = put_own_prop_unchecked(vm, ptr, atom, v).map_err(|_| make_err(vm, &vm_text(2, "")));
    vm.pop_roots(r_val);
    res
}

fn vm_text(code: u32, detail: &str) -> String {
    let mut dst = vec![0; detail.len() + 64];
    let len = ffi::tui_vm_text(code, detail.as_bytes(), &mut dst).unwrap();
    assert!(len > 0 && len as usize <= dst.len());
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}
