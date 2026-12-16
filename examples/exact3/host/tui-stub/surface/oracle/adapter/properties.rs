fn surface_fields(group: u32) -> impl Iterator<Item = (u16, String)> {
    (0..).map_while(move |cursor| {
        let mut dst = [0; 24];
        let field = ffi::tui_surface_field(group, cursor, &mut dst).unwrap();
        assert_ne!(field, u64::MAX);
        if field == 0 {
            return None;
        }
        Some((
            (field >> 32) as u16,
            std::str::from_utf8(&dst[..field as u32 as usize])
                .unwrap()
                .into(),
        ))
    })
}
fn surface_object(
    vm: &mut Vm,
    group: u32,
    what: &str,
    mut get: impl FnMut(&mut Vm, u16) -> Result<JsValue, JsValue>,
) -> Result<JsValue, JsValue> {
    let obj = alloc_object_with_proto(vm, vm.roots.intrinsics.object_proto, 5)
        .map_err(|_| make_err(vm, &format!("out of memory allocating {what}")))?;
    let root = vm.push_root(JsValue::from_object(obj));
    for (slot, name) in surface_fields(group) {
        assert_eq!(surface_property(group, slot, root), 2);
        let v = get(vm, slot)?;
        set_prop(vm, root, &name, v)?;
    }
    let out = vm.root_at(root);
    vm.pop_roots(root);
    Ok(out)
}

fn build_caps_obj(vm: &mut Vm, caps: TerminalCapabilities) -> Result<JsValue, JsValue> {
    surface_object(vm, 3, "capabilities", |vm, slot| match slot {
        11 => alloc_str(vm, caps.colors_name()),
        12 => alloc_str(vm, caps.graphics.name()),
        13 => Ok(JsValue::from_f64(f64::from(caps.cell_px_w))),
        14 => Ok(JsValue::from_f64(f64::from(caps.cell_px_h))),
        15 => Ok(JsValue::from_bool(caps.dark)),
        _ => unreachable!(),
    })
}
fn build_geom_obj(vm: &mut Vm, geom: SurfaceGeometry) -> Result<JsValue, JsValue> {
    surface_object(vm, 4, "geometry", |_, slot| {
        Ok(match slot {
            16 => JsValue::from_f64(geom.cols as f64),
            17 => JsValue::from_f64(geom.rows as f64),
            18 => JsValue::from_bool(geom.visible),
            19 => JsValue::from_f64(geom.mount_gen as f64),
            _ => unreachable!(),
        })
    })
}
fn build_ack_obj(vm: &mut Vm, ack: PresentAck) -> Result<JsValue, JsValue> {
    surface_object(vm, 5, "present ack", |_, slot| {
        Ok(match slot {
            20 => JsValue::from_f64(ack.submitted_gen as f64),
            21 => JsValue::from_f64(ack.presented_gen as f64),
            22 => JsValue::from_bool(ack.dropped),
            23 => JsValue::from_f64(f64::from(ack.last_flush_ms)),
            _ => unreachable!(),
        })
    })
}
