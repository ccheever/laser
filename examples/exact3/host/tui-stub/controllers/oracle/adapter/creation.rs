struct SurfaceJsContext {
    store: Arc<SurfaceStore>,
    wake: Arc<dyn Fn() + Send + Sync>,
    session: [u64; 5],
    keys: Vec<u64>,
    entries: Vec<Option<Registration>>,
}

thread_local! {
    static SURFACE_CTX: RefCell<Option<SurfaceJsContext>> = const {RefCell::new(None)};
}

fn surface_text(code: u32, detail: &str) -> String {
    let mut dst = vec![0; detail.len() + 64];
    let n = ffi::tui_surface_text(code, detail.as_bytes(), &mut dst).unwrap() as usize;
    assert!(n > 0 && n <= dst.len());
    dst.truncate(n);
    String::from_utf8(dst).unwrap()
}

fn make_err(vm: &mut Vm, msg: &str) -> JsValue {
    make_error_with_proto(vm, vm.roots.intrinsics.error_proto, "Error", msg)
}

fn surface_error(vm: &mut Vm, code: u32) -> JsValue {
    make_err(vm, &surface_text(code, ""))
}

fn alloc_str(vm: &mut Vm, s: &str) -> Result<JsValue, JsValue> {
    vm.alloc_str(s)
        .map(JsValue::from_string)
        .map_err(|_| surface_error(vm, 1))
}

fn set_prop(vm: &mut Vm, root: usize, key: &str, v: JsValue) -> Result<(), JsValue> {
    let held = vm.push_root(v);
    let atom = vm.roots.atoms.intern(key);
    let ptr = vm.root_at(root).as_ptr().unwrap();
    let result =
        put_own_prop_unchecked(vm, ptr, atom, vm.root_at(held)).map_err(|_| surface_error(vm, 2));
    vm.pop_roots(held);
    result
}

fn methods(
    vm: &mut Vm,
    root: usize,
    module: u16,
    group: u32,
    diagnostic: u32,
) -> Result<(), String> {
    for (op, key) in surface_fields(group) {
        if op == 10 {
            continue;
        }
        let f = alloc_external_native_fn(vm, &key, module, op)
            .map_err(|_| surface_text(diagnostic, &key))?;
        set_prop(vm, root, &key, JsValue::from_object(f))
            .map_err(|_| surface_text(diagnostic + 1, &key))?;
    }
    Ok(())
}

pub fn install_surface_tui_api(
    vm: &mut Vm,
    store: Arc<SurfaceStore>,
    wake: Arc<dyn Fn() + Send + Sync>,
) -> Result<(), String> {
    let (mut step, mut ok) = (0, true);
    let (mut registry, mut bag, mut unsub, mut tui) = (0, 0, 0, 0);
    let mut module = 0;
    let mut value = JsValue::UNDEFINED;
    loop {
        step = ffi::tui_surface_boot(step, ok).unwrap();
        let proto = vm.roots.intrinsics.object_proto;
        let global = vm.roots.intrinsics.global_obj;
        ok = true;
        match step {
            1 => {
                static MODULE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
                module = register_named_external_native(
                    vm,
                    MODULE.get_or_init(|| surface_text(11, "")),
                    dispatch_surface_native,
                );
            }
            2 | 5 | 7 | 9 | 13 => {
                let cap = if step == 9 { 6 } else { 4 };
                match alloc_object_with_proto(vm, proto, cap) {
                    Ok(ptr) => {
                        value = JsValue::from_object(ptr);
                        match step {
                            2 => registry = vm.push_root(value),
                            9 => bag = vm.push_root(value),
                            13 => tui = vm.push_root(value),
                            _ => (),
                        }
                    }
                    Err(_) => ok = false,
                }
            }
            3 => match alloc_array(vm, 0, ElementsKind::PackedValues) {
                Ok(p) => value = JsValue::from_object(p),
                Err(_) => ok = false,
            },
            4 | 6 | 8 => {
                let key = surface_name([2, 8, 9][(step / 2 - 2) as usize]);
                ok = set_prop(vm, registry, &key, value).is_ok();
            }
            10 => {
                methods(vm, bag, module, 2, 20)?;
                match alloc_external_native_fn(vm, &surface_text(12, ""), module, 10) {
                    Ok(ptr) => unsub = vm.push_root(JsValue::from_object(ptr)),
                    Err(_) => ok = false,
                }
            }
            11 => {
                let atom = vm.roots.atoms.intern(&surface_text(13, ""));
                value = get_prop_by_atom(vm, JsValue::from_object(global), atom);
                ok = value.is_object();
            }
            12 => tui = vm.push_root(value),
            14 => {
                let atom = vm.roots.atoms.intern(&surface_text(13, ""));
                ok = put_own_prop_unchecked(vm, global, atom, vm.root_at(tui)).is_ok();
            }
            15 => methods(vm, tui, module, 1, 22)?,
            16 => {
                vm.pop_roots(tui);
                let mut session = [0; 5];
                assert!(
                    ffi::tui_surface_context(
                        registry as u64,
                        bag as u64,
                        unsub as u64,
                        &mut session
                    )
                    .unwrap()
                );
                SURFACE_CTX.with(|c| {
                    *c.borrow_mut() = Some(SurfaceJsContext {
                        store,
                        wake,
                        session,
                        keys: vec![],
                        entries: vec![],
                    })
                });
                return Ok(());
            }
            100.. => return Err(surface_text(step, "")),
            _ => unreachable!(),
        }
    }
}

pub fn set_surface_reload_state(active_gen: u64, staging: bool) {
    SURFACE_CTX.with(|c| {
        if let Some(ctx) = c.borrow_mut().as_mut() {
            surface_step(&mut ctx.session, 0, active_gen, u64::from(staging));
        }
    })
}

pub fn clear_surface_tui_api() {
    assert_eq!(ffi::tui_surface_boot(16, true).unwrap(), 0);
    SURFACE_CTX.with(|c| *c.borrow_mut() = None);
}

pub fn dispose_surface_listeners_for_gen(vm: &mut Vm, target_gen: u64) {
    let slots = SURFACE_CTX.with(|c| {
        let mut b = c.borrow_mut();
        let ctx = b.as_mut()?;
        Some((ctx.session[2] as usize, ctx.detach(target_gen)))
    });
    if let Some((registry, retired)) = slots {
        for entry in retired {
            if let Ok(p) = listener_array(vm, registry, &entry.bucket(), entry.key()) {
                let _ = array_delete(vm, p, entry.slot as usize);
            }
        }
    }
}
