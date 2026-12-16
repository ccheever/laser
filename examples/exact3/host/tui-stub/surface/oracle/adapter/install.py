"""Install only in the scratch copy. Require exact spans in the pinned source."""
from pathlib import Path
from runpy import run_path
import os


def install_surface(src, replace_between):
    path = src / "surface_js.rs"
    code = path.read_text()

    def edit(old, new, n=1):
        nonlocal code
        assert code.count(old) == n, (old, code.count(old))
        code = code.replace(old, new)

    def span(first, end, new):
        nonlocal code
        code = replace_between(code, first, end, new)

    code, marker, _ = code.partition("fn invoke_listener_array(")
    assert marker
    code += Path("surface/oracle/adapter/dispatch.rs").read_text()
    span("    val.as_f64()\n        .filter", "fn get_or_create_listener_array(", """
    let mut value=[0];
    ffi::tui_surface_mount(val.as_f64()?,&mut value).unwrap().then_some(value[0])
}""")
    edit("Result<Arc<[u8]>, JsValue>", "Result<Snapshot, JsValue>")
    edit(".map(Arc::<[u8]>::from)",".map(capture_surface)",2)
    edit("unwrap_or(0.0) as u32;", "unwrap_or(0.0);", 2)
    span("            let format = match fmt_str", "            if staging {",
         "            let frame=pixel_fields(vm,width,height,data,[fmt_str,mode_str,fit_str])?;")
    edit(".max(0.0) as usize;", ";", 2)
    edit("let frame = CellFrame::new(cols, rows, data).map_err(|e| make_err(vm, &e))?;",
         "let frame=cell_fields(vm,cols,rows,data)?;")
    code += "\n" + Path("surface/oracle/adapter/frames.rs").read_text()
    tmp = Path(os.environ["TUI_ABI"]).parent
    if not os.environ.get("TUI_REGISTRY_READY"):
        run_path("surface/oracle/registry.py")["build"](tmp)
    code += f'''
#[link(name="registry", kind="static")]
unsafe extern "C" {{}}
mod registry {{ include!(r#"{tmp / "registry.rs"}"#); }}
'''
    span("    r_listeners: usize,", "\n}", "    registry: registry::host::Session, pages: Vec<ListenerPage>,")
    span("            r_listeners,\n            r_methods,", "        });\n    });\n    Ok(())",
         "            registry: new_registry(r_listeners,r_methods,r_unsub_fn), pages: Vec::new(),")
    edit("r_unsub_fn, staging)", "r_unsub_fn, mut session)")
    span("        let borrow = cell.borrow();", "    });\n\n    match op {", """
        let mut borrow=cell.borrow_mut();
        let ctx=borrow.as_mut().expect("SURFACE_CTX installed");
        let [generation,staging,listeners,methods,unsub,..]=ctx.snapshot();
        (ctx.store.clone(),ctx.wake.clone(),listeners as usize,methods as usize,unsub as usize,[generation,staging])""")
    edit("            ctx.active_gen = active_gen;\n            ctx.staging = staging;",
         "            assert!(ctx.registry.publish(0,active_gen,u64::from(staging)).unwrap());")
    span("        let mut doomed = Vec::new();", "    }) else {",
         "        Some((ctx.snapshot()[2] as usize,ctx.detach(target_gen)))")
    edit("*cell.borrow_mut() = None;", "if let Some(mut ctx)=cell.borrow_mut().take(){assert!(ctx.registry.close(0).unwrap());}")
    span("            if idx < 0.0 {", "            if let Ok(arr) =", """
            let mut slot=[0];
            let key_opt=match ffi::tui_surface_unsubscribe(idx,key_arg.is_null() || key_arg.is_undefined(), &mut slot).unwrap() {
                0=>return Ok(JsValue::UNDEFINED),
                1=>None,
                2=>Some(to_string_val(vm,key_arg)?),
                _=>unreachable!(),
            };""")
    edit("array_delete(vm, arr, idx as usize)", "array_delete(vm, arr, slot[0] as usize)")
    edit('make_err(vm, "Detached TypedArray")', 'make_err(vm, &surface_name(21))', 2)
    edit('make_err(vm, "Detached ArrayBuffer")', 'make_err(vm, &surface_name(22))')
    edit('make_err(vm, "expected Uint8Array or ArrayBuffer")', 'make_err(vm, &surface_name(20))')
    span('    if !this.is_object() {', '    let atom = vm.roots.atoms.intern("__id");',
         '    surface_accept(vm,&mut [0;2],4,u64::from(this.is_object()))?;')
    span("            if id.is_empty() {", "            let proto = vm.roots.intrinsics.object_proto;",
         """            let action=surface_accept(vm,&mut session,op,id.len() as u64)?;
            let _=store.register(&id);
            if surface_wake(action) {wake();}""")
    edit("if staging {\n                return build_ack_obj", "if surface_step(&mut session,op,0,0)==3 {\n                return build_ack_obj",2)
    edit("if staging {","if surface_step(&mut session,op,0,0)==5 {")
    edit("if store.generation() != gen_before {","if surface_wake(surface_step(&mut session,1,gen_before,store.generation())) {",3)
    for _ in range(2):
        span("            if !cb.is_object() {", "            let r_cb = vm.push_root(cb);", """
            let bucket_name=surface_name(surface_accept(vm,&mut session,op,u64::from(cb.is_object()))?);
            let bucket=bucket_name.as_str();""")
    edit('r_listeners, "caps", None', 'r_listeners, bucket, None')
    edit('r_unsub_fn, "caps", None', 'r_unsub_fn, bucket, None')
    span("                    ctx.gen_entries\n","                }\n            });\n            bind_unsubscribe",
         '                    ctx.remember(op,"",idx);')
    span("                    ctx.gen_entries.push((","                }\n            });\n            bind_unsubscribe",
         "                    ctx.remember(op,&id,idx);")
    code += "\n" + Path("surface/oracle/adapter/session.rs").read_text()
    span("fn build_caps_obj(", "fn extract_arc_bytes(",
         Path("surface/oracle/adapter/properties.rs").read_text())
    span("            let id_str = alloc_str(vm, &id)?;", "            let out = vm.root_at(r_handle);", """
            for (slot, name) in surface_fields(2) {
                let v=match surface_property(2,slot,r_methods) {
                    2=>{
                    alloc_str(vm,&id)?
                },1=>{
                    let a=vm.roots.atoms.intern(&name);
                    get_prop_by_atom(vm, vm.root_at(r_methods), a)
                }, _=>unreachable!()};
                set_prop(vm, r_handle, &name, v)?;
            }""")
    span("    let mod_id =","    SURFACE_CTX.with(|cell| {",
         Path("surface/oracle/adapter/setup.rs").read_text())
    path.write_text(code)


def install_wire(src):
    path = src / "wire.rs"
    imports, marker, _ = path.read_text().partition("const MAX_DEPTH: usize = 64;")
    assert marker
    adapter = Path("surface/oracle/adapter")
    tmp = Path(os.environ["TUI_ABI"]).parent
    if not os.environ.get("TUI_WIRE_READY"):
        build=run_path("surface/oracle/transport.py")["build"]
        for name in ("transport","messages"):
            build(tmp,name)
    imports = imports.replace(", Value as PlanValue","").replace("use std::rc::Rc;","")
    for name in ("transport","messages"):
        imports+=f'''
#[link(name="{name}", kind="static")]
unsafe extern "C" {{}}
mod {name} {{ include!(r#"{tmp / (name+".rs")}"#); }}
'''
    path.write_text(imports + "\n".join((adapter / name).read_text() for name in
                                         ("signature.rs", "pieces.rs", "args.rs", "conversion.rs")))
