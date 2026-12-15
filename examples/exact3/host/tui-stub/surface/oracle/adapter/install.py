"""Install only in the scratch copy. Require exact spans in the pinned source."""
from pathlib import Path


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

    span("    val.as_f64()\n        .filter", "fn get_or_create_listener_array(", """
    let mut value=[0];
    ffi::tui_surface_mount(val.as_f64()?,&mut value).unwrap().then_some(value[0])
}""")
    edit("unwrap_or(0.0) as u32;", "unwrap_or(0.0);", 2)
    span("            let format = match fmt_str", "            if staging {",
         "            let frame=pixel_fields(vm,width,height,data,[fmt_str,mode_str,fit_str])?;")
    edit(".max(0.0) as usize;", ";", 2)
    edit("let frame = CellFrame::new(cols, rows, data).map_err(|e| make_err(vm, &e))?;",
         "let frame=cell_fields(vm,cols,rows,data)?;")
    code += "\n" + Path("surface/oracle/adapter/frames.rs").read_text()
    span("    active_gen: u64,", "\n}", """    session: [u64;2],
    keys: Vec<u64>,
    entries: Vec<Option<Registration>>,""")
    span("            active_gen: 0,", "        });\n    });\n    Ok(())", """            session: [0;2],
            keys: vec![],
            entries: vec![],""")
    edit("r_unsub_fn, staging)", "r_unsub_fn, mut session)")
    edit("            ctx.staging,", "            ctx.session,")
    edit("            ctx.active_gen = active_gen;\n            ctx.staging = staging;",
         "            surface_step(&mut ctx.session,0,active_gen,u64::from(staging));")
    span("        let mut doomed = Vec::new();", "        Some((ctx.r_listeners, doomed))",
         "        let doomed=ctx.detach(target_gen);")
    edit('make_err(vm, "Detached TypedArray")', 'make_err(vm, &surface_name(21))', 2)
    edit('make_err(vm, "Detached ArrayBuffer")', 'make_err(vm, &surface_name(22))')
    edit('make_err(vm, "expected Uint8Array or ArrayBuffer")', 'make_err(vm, &surface_name(20))')
    span('    if !this.is_object() {', '    let atom = vm.roots.atoms.intern("__id");',
         '    surface_accept(vm,&mut [0;2],4,u64::from(this.is_object()))?;')
    span("            if id.is_empty() {", "            let proto = vm.roots.intrinsics.object_proto;",
         """            let action=surface_accept(vm,&mut session,op,id.len() as u64)?;
            let _=store.register(&id);
            if action==1 {wake();}""")
    edit("if staging {\n                return build_ack_obj", "if surface_step(&mut session,op,0,0)==3 {\n                return build_ack_obj",2)
    edit("if staging {","if surface_step(&mut session,op,0,0)==5 {")
    edit("if store.generation() != gen_before {","if surface_step(&mut session,1,gen_before,store.generation())==1 {",3)
    for _ in range(2):
        span("            if !cb.is_object() {", "            let r_cb = vm.push_root(cb);", """
            let bucket_name=surface_name(surface_accept(vm,&mut session,op,u64::from(cb.is_object()))?);
            let bucket=bucket_name.as_str();""")
    edit('r_listeners, "caps", None', 'r_listeners, bucket, None')
    edit('r_unsub_fn, "caps", None', 'r_unsub_fn, bucket, None')
    span("                    ctx.gen_entries\n","                }\n            });\n            bind_unsubscribe",
         "                    ctx.remember(op,bucket,None,idx);")
    span("                    ctx.gen_entries.push((","                }\n            });\n            bind_unsubscribe",
         "                    ctx.remember(op,bucket,Some(id.clone()),idx);")
    code += "\n" + Path("surface/oracle/adapter/session.rs").read_text()
    span("fn build_caps_obj(", "fn extract_arc_bytes(",
         Path("surface/oracle/adapter/properties.rs").read_text())
    span("            let id_str = alloc_str(vm, &id)?;", "            let out = vm.root_at(r_handle);", """
            for (slot, name) in surface_fields(2) {
                let v=if slot==10 {
                    alloc_str(vm,&id)?
                } else {
                    let a=vm.roots.atoms.intern(&name);
                    get_prop_by_atom(vm, vm.root_at(r_methods), a)
                };
                set_prop(vm, r_handle, &name, v)?;
            }""")
    for group, target, prefix in [(2, "r_methods", "surface"), (1, "r_tui", "tui")]:
        span("    for (name, op) in [", f'            .map_err(|_| format!("failed setting {prefix}.', f"""
    for (op, name) in surface_fields({group}) {{
        if op==10 {{ continue; }}
        let f = alloc_external_native_fn(vm, &name, mod_id, op)
            .map_err(|_| format!("OOM allocating {prefix}.{{name}}"))?;
        set_prop(vm, {target}, &name, JsValue::from_object(f))""")
    path.write_text(code)


def install_wire(src, replace_between):
    path = src / "wire.rs"
    code = path.read_text().split("/// Convert a JS return value")[0]
    code = code.replace("use std::rc::Rc;", "").replace("const MAX_DEPTH: usize = 64;", "")
    code = replace_between(code, "pub fn source_signature(", "/// Decode canonical",
                           Path("surface/oracle/adapter/signature.rs").read_text())
    code = replace_between(code, "    if depth > MAX_DEPTH {", "        (TypeKind::Number,", """
    let tag=match val {
        PlanValue::Number(_)=>0,PlanValue::Bool(_)=>1,
        PlanValue::HeapStr(_)|PlanValue::InlineStr(_)=>2,PlanValue::Unit=>3,
        PlanValue::Option(None)=>4,PlanValue::Option(Some(_))=>5,
        PlanValue::List(_)=>6,PlanValue::Record(_)=>7,
    };
    let action=wire_action(plan,ty,depth,false,tag,0)?;
    let row=&plan.types[ty.0 as usize];
    match (action, val) {""")
    for tag, kind in enumerate(("Number", "Bool", "String", "Unit", "Option", "Option", "List", "Record")):
        old = f"(TypeKind::{kind},"
        assert old in code
        code = code.replace(old, f"({tag},", 1)
    for kind in ("list", "option"):
        code = code.replace(f'row.elem.ok_or("{kind} type missing elem")?', "row.elem.unwrap()")
    path.write_text(code + Path("surface/oracle/adapter/conversion.rs").read_text())
