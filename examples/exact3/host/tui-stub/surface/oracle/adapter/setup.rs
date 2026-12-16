    let mut module = None;
    let (mut r_listeners, mut r_methods, mut r_unsub_fn, mut r_tui) = (0, 0, 0, 0);
    let mut existing = JsValue::UNDEFINED;
    for step in 0.. {
        let mut bytes = [0; 24];
        let word = ffi::tui_surface_setup(step, existing.is_object(), &mut bytes).unwrap();
        let name = std::str::from_utf8(&bytes[..word as u32 as usize]).unwrap();
        let arg = (word >> 32) as u16;
        let op = word >> 48;
        let proto = vm.roots.intrinsics.object_proto;
        match op {
            0 => {
                assert!(module.is_some());
                vm.pop_roots(r_tui);
                break;
            }
            1 => {
                // Native registration retains a static key across snapshot restores.
                const MODULE: &str = "exact-tui-stub/surface";
                assert_eq!(name, MODULE);
                module = Some(register_named_external_native(
                    vm,
                    MODULE,
                    dispatch_surface_native,
                ))
            }
            2 => {
                let ptr = alloc_object_with_proto(vm, proto, arg)
                    .map_err(|_| "OOM allocating surface listeners")?;
                r_listeners = vm.push_root(JsValue::from_object(ptr));
            }
            3 | 4 => {
                let ptr = if op == 3 {
                    alloc_array(vm, 0, ElementsKind::PackedValues)
                        .map_err(|_| "OOM allocating caps listener array")?
                } else {
                    alloc_object_with_proto(vm, proto, arg)
                        .map_err(|_| format!("OOM allocating {name} listener map"))?
                };
                set_prop(vm, r_listeners, name, JsValue::from_object(ptr))
                    .map_err(|_| format!("failed setting listeners.{name}"))?;
            }
            5 => {
                let ptr = alloc_object_with_proto(vm, proto, arg)
                    .map_err(|_| "OOM allocating surface methods")?;
                r_methods = vm.push_root(JsValue::from_object(ptr));
            }
            6 | 11 => {
                let (scope, target) = if op == 6 {
                    ("surface", r_methods)
                } else {
                    ("tui", r_tui)
                };
                let f = alloc_external_native_fn(vm, name, module.unwrap(), arg)
                    .map_err(|_| format!("OOM allocating {scope}.{name}"))?;
                set_prop(vm, target, name, JsValue::from_object(f))
                    .map_err(|_| format!("failed setting {scope}.{name}"))?;
            }
            7 => {
                let f = alloc_external_native_fn(vm, name, module.unwrap(), arg)
                    .map_err(|_| format!("OOM allocating {name}"))?;
                r_unsub_fn = vm.push_root(JsValue::from_object(f));
            }
            8 => {
                let atom = vm.roots.atoms.intern(name);
                let global = vm.roots.intrinsics.global_obj;
                existing = get_prop_by_atom(vm, JsValue::from_object(global), atom);
            }
            9 => r_tui = vm.push_root(existing),
            10 => {
                let ptr =
                    alloc_object_with_proto(vm, proto, arg).map_err(|_| "OOM allocating tui")?;
                r_tui = vm.push_root(JsValue::from_object(ptr));
                let atom = vm.roots.atoms.intern(name);
                let global = vm.roots.intrinsics.global_obj;
                let v = vm.root_at(r_tui);
                put_own_prop_unchecked(vm, global, atom, v)
                    .map_err(|_| "OOM assigning globalThis.tui")?;
            }
            _ => panic!("invalid installation request {op}"),
        }
    }
