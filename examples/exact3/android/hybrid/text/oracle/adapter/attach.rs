pub fn install_with_bridge<B: AndroidShaperBridge + 'static>(
    engine: &mut CoreEngine,
    plan: Option<&exact_plan::Plan>,
    bridge: B,
) {
    let next =
        |op| crate::ah_k::ah_tier_attach(op, plan.is_some(), cfg!(exact_core_product)).unwrap();
    assert_eq!(next(0), 1);
    let mut raw = AndroidShaper::new(bridge);
    let mut request = next(1);
    if request == 2 {
        register_plan_stacks(&mut raw, plan.unwrap());
        request = next(request);
    }
    let shaper = Rc::new(RefCell::new(raw));
    let for_driver = shaper.clone();
    let ops: Box<dyn Tier2SessionOps> = Box::new(Tier2HostState {
        shaper,
        env_revision: Cell::new(0),
    });
    match request {
        #[cfg(exact_core_product)]
        3 => engine.set_tier2_shaper_attach(
            Box::new(move || {
                let s: Rc<RefCell<dyn Shaper>> = for_driver.clone();
                Box::new(move |driver| exact_core_layout::attach_shaper(driver, s))
            }),
            Box::new(ops),
        ),
        #[cfg(not(exact_core_product))]
        4 => engine.set_tier2_layout_factory(
            Box::new(move || {
                let s: Rc<RefCell<dyn Shaper>> = for_driver.clone();
                exact_core_layout::driver_all_with_inline(s)
            }),
            Box::new(ops),
        ),
        _ => unreachable!(),
    }
}

#[cfg(target_os = "android")]
pub unsafe fn install_jni(
    engine: &mut CoreEngine,
    plan: Option<&exact_plan::Plan>,
    vm: *const *const *const std::ffi::c_void,
    env: *const *const *const std::ffi::c_void,
    measurer: *mut std::ffi::c_void,
) -> bool {
    let mut sdk = 0;
    let mut local = std::ptr::null_mut();
    let mut bridge = None;
    let mut op = crate::ah_k::ah_tier_jni(0, true).unwrap();
    loop {
        let ok = match op {
            0 => return false,
            1 => {
                sdk = crate::jni::tier2::query_sdk_int(env);
                true
            }
            2 => {
                local = crate::jni::tier2::read_measurer_shaper(env, measurer);
                !local.is_null()
            }
            3 => {
                bridge = exact_text_android::jni::JniAndroidShaperBridge::new(vm, env, local, sdk);
                bridge.is_some()
            }
            4 => {
                crate::jni::delete_local_ref(env, local);
                bridge.is_some()
            }
            5 => {
                install_with_bridge(engine, plan, bridge.take().unwrap());
                true
            }
            6 => return true,
            _ => unreachable!(),
        };
        op = crate::ah_k::ah_tier_jni(op, ok).unwrap();
    }
}

fn boot_plan<E, P, T>(
    decode: impl FnOnce() -> Result<(E, P), String>,
    install: impl FnOnce(&mut E, &P) -> bool,
    open: impl FnOnce(E) -> Result<T, String>,
) -> Result<T, String> {
    let start = crate::ah_k::ah_tier_boot(0, true).unwrap();
    assert_eq!(start, 1);
    let result = decode();
    let request = crate::ah_k::ah_tier_boot(start, result.is_ok()).unwrap();
    let (mut engine, plan) = match request {
        2 => result.unwrap(),
        4 => return Err(result.err().unwrap()),
        _ => unreachable!(),
    };
    let ready = install(&mut engine, &plan);
    match crate::ah_k::ah_tier_boot(request, ready).unwrap() {
        3 => open(engine),
        5 => {
            let mut dst = [0; 64];
            let size = crate::ah_k::ah_tier_error(&mut dst).unwrap();
            Err(String::from_utf8(dst[..usize::try_from(size).unwrap()].to_vec()).unwrap())
        }
        _ => unreachable!(),
    }
}
