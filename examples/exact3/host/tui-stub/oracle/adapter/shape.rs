fn fields(kind: u32, mask: u32) -> impl Iterator<Item = (u32, String)> {
    let n = ffi::tui_capacity(kind).unwrap();
    (0..n).filter_map(move |cursor| {
        let mut bytes = [0; 24];
        let field = ffi::tui_shape(kind, mask, cursor, &mut bytes).unwrap();
        if field == 0 {
            return None;
        }
        let name = std::str::from_utf8(&bytes[..field as u32 as usize])
            .unwrap()
            .to_string();
        Some(((field >> 32) as u32, name))
    })
}

fn build_fields(
    vm: &mut Vm,
    kind: u32,
    mask: u32,
    error: &str,
    mut operand: impl FnMut(&mut Vm, u32) -> Result<JsValue, JsValue>,
) -> Result<JsValue, JsValue> {
    let proto = vm.roots.intrinsics.object_proto;
    let size = ffi::tui_capacity(kind).unwrap();
    let obj = alloc_object_with_proto(vm, proto, size as u16).map_err(|_| make_err(vm, error))?;
    let root = vm.push_root(JsValue::from_object(obj));
    for (field, key) in fields(kind, mask) {
        let val = operand(vm, field)?;
        set_prop(vm, root, &key, val)?;
    }
    let obj = vm.root_at(root);
    vm.pop_roots(root);
    Ok(obj)
}

fn build_diag_obj(vm: &mut Vm, d: &ReloadDiagnostic) -> Result<JsValue, JsValue> {
    let mask = u32::from(d.file.is_some())
        | (u32::from(d.line.is_some()) << 1)
        | (u32::from(d.column.is_some()) << 2)
        | (u32::from(d.fix.is_some()) << 3);
    build_fields(
        vm,
        2,
        mask,
        "OOM allocating ReloadDiagnostic",
        |vm, field| match field {
            25 => alloc_str(vm, d.file.as_ref().unwrap()),
            26 => Ok(JsValue::from_f64(d.line.unwrap() as f64)),
            27 => Ok(JsValue::from_f64(d.column.unwrap() as f64)),
            28 => alloc_str(vm, &d.id),
            29 => alloc_str(vm, &d.message),
            30 => alloc_str(vm, d.fix.as_ref().unwrap()),
            _ => unreachable!(),
        },
    )
}

fn build_status_obj(vm: &mut Vm, st: &ReloadStatus) -> Result<JsValue, JsValue> {
    build_fields(
        vm,
        1,
        0,
        "OOM allocating ReloadStatus",
        |vm, field| match field {
            15 => Ok(JsValue::from_bool(st.enabled)),
            16 => Ok(JsValue::from_f64(st.generation as f64)),
            17 => Ok(JsValue::from_bool(st.auto_reload)),
            18 => alloc_str(vm, st.overlay.as_str()),
            19 => alloc_str(vm, st.phase.as_str()),
            20 => Ok(JsValue::from_bool(st.pending_contract)),
            21 => Ok(JsValue::from_bool(st.pending_ts)),
            22 => Ok(JsValue::from_bool(st.can_rollback)),
            23 => Ok(JsValue::from_f64(st.reloads_in_vm as f64)),
            24 => st
                .last_error
                .as_ref()
                .map_or(Ok(JsValue::NULL), |d| build_diags_array(vm, d)),
            _ => unreachable!(),
        },
    )
}

fn build_result_obj(vm: &mut Vm, res: &ReloadResult) -> Result<JsValue, JsValue> {
    build_fields(
        vm,
        3,
        0,
        "OOM allocating ReloadResult",
        |vm, field| match field {
            31 => Ok(JsValue::from_bool(res.ok)),
            16 => Ok(JsValue::from_f64(res.generation as f64)),
            32 => Ok(JsValue::from_bool(res.rolled_back)),
            33 => {
                let slots = alloc_array(vm, res.reset_slots.len(), ElementsKind::PackedValues)
                    .map_err(|_| make_err(vm, "OOM allocating resetSlots"))?;
                let r = vm.push_root(JsValue::from_object(slots));
                for name in &res.reset_slots {
                    let s = alloc_str(vm, name)?;
                    let ptr = vm.root_at(r).as_ptr().unwrap();
                    array_push(vm, ptr, s).map_err(|_| make_err(vm, "OOM pushing resetSlot"))?;
                }
                let val = vm.root_at(r);
                vm.pop_roots(r);
                Ok(val)
            }
            34 => Ok(JsValue::from_bool(res.route_reset)),
            35 => Ok(JsValue::from_f64(res.duration_ms as f64)),
            36 => build_diags_array(vm, &res.diagnostics),
            _ => unreachable!(),
        },
    )
}

fn build_kernel_obj(vm: &mut Vm, snap: &KernelOverrideSnapshot) -> Result<JsValue, JsValue> {
    build_fields(
        vm,
        4,
        0,
        "OOM allocating KernelOverrideStatus",
        |vm, field| match field {
            37 => alloc_str(vm, &snap.name),
            38 => alloc_str(vm, if snap.is_vm { "vm" } else { "aot" }),
            16 => Ok(JsValue::from_f64(snap.generation as f64)),
            39 => Ok(JsValue::from_f64(snap.last_ms)),
            24 => snap
                .last_error
                .as_deref()
                .map_or(Ok(JsValue::NULL), |e| alloc_str(vm, e)),
            _ => unreachable!(),
        },
    )
}
