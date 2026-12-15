from pathlib import Path
import os, shutil

def replace_between(src,begin,end,body):
    a=src.index(begin)
    b=src.index(end,a+len(begin))
    return src[:a]+body+"\n\n"+src[b:]

def install(crate,tmp):
    src=crate/"src"
    lib=src/"lib.rs"
    lib.write_text(lib.read_text()+'\n#[allow(unused_imports)]\nmod tui_abi { include!(env!("TUI_ABI")); }\n')
    os.environ["TUI_ABI"] = str(tmp/"joined.rs")
    (crate/"build.rs").write_text("""
fn main() {
    let path=std::env::var("TUI_ABI").unwrap();
    let dir=std::path::Path::new(&path).parent().unwrap();
    println!("cargo:rustc-link-search=native={}",dir.display());
    println!("cargo:rustc-link-lib=static=joined");
    println!("cargo:rerun-if-changed={}/libjoined.a",dir.display());
}
""")
    from runpy import run_path
    surface = run_path("surface/oracle/adapter/install.py")
    surface["install_surface"](src, replace_between)
    surface["install_wire"](src)
    from groups import inventory
    for name in inventory()[0]:
        installer=Path(name, "oracle/adapter/install.py")
        if name != "surface" and installer.is_file():
            run_path(str(installer))["install"](src, replace_between)
    reload=src/"reload.rs"
    code=reload.read_text()
    code=code.replace('#[cfg(feature = "dev-reload")]\nuse std::collections::VecDeque;', "use crate::tui_abi::ffi;")
    code=replace_between(code,'#[cfg(feature = "dev-reload")]\npub struct GenerationRing',
                         '/// Portable non-blocking',Path("oracle/adapter/ring.rs").read_text())
    from adapter.hot import hot
    reload.write_text(native(status(shape(hot(metrics(labels(code)))))))
    with (crate/"examples/harvest.rs").open("a") as out:
        out.write('\n#[allow(unused_imports)] mod tui_abi { include!(env!("TUI_ABI")); }\n')
    shutil.copyfile("oracle/adapter/wake.rs",src/"wake.rs")

def labels(code):
    code=replace_between(code,"impl ReloadPhase {","#[derive(Clone, Debug, Default, PartialEq, Eq)]",
                         Path("oracle/adapter/labels.rs").read_text())
    code=replace_between(code,"    pub fn format_one_line(&self) -> String {\n        match",
                         "/// Controls which host-rendered","}")
    code=replace_between(code, "impl OverlayMode {\n    pub fn as_str(self) -> &'static str {\n        match",
                         "#[derive(Clone, Debug)]\npub struct ReloadStatus","")
    return replace_between(code, "/// Return the compiled-in profile", "/// Bounded 8-entry","")

def metrics(code):
    code=code.replace("use std::collections::{BTreeMap, HashMap};","use std::collections::HashMap;")
    code=replace_between(code, "impl KernelMetricsEntry {", "/// Snapshot returned synchronously",
                         Path("oracle/adapter/metrics.rs").read_text())
    return replace_between(code,"/// Session-scoped registry", "/// Asynchronous events emitted", "")

def shape(code):
    code=replace_between(code,"fn build_diag_obj(","fn build_diags_array(",
                         Path("oracle/adapter/shape.rs").read_text())
    # Remove the old status and result builders after build_diags_array.
    p=code.index("fn build_diags_array(")
    code=code[:p]+replace_between(code[p:],"fn build_status_obj(","fn dispatch_hot_native(","")
    code=replace_between(code,"            let proto = vm.roots.intrinsics.object_proto;\n            for snap in snaps {",
                         "                let arr_ptr = vm.root_at(r_arr).as_ptr().unwrap();",
                         """            for snap in snaps {
                let item = build_kernel_obj(vm, &snap)?;""")
    return replace_between(code,"    let hot_obj = alloc_object_with_proto(vm, obj_proto, 13)",
                           "    // Attach onto", """
    let size=ffi::tui_capacity(0).unwrap();
    let hot_obj = alloc_object_with_proto(vm, obj_proto, size as u16)
        .map_err(|_| "OOM allocating tui.hot".to_string())?;
    let r_hot_obj = vm.push_root(JsValue::from_object(hot_obj));
    for (op,name) in fields(0,0) {
        let val=match op {
            15=>JsValue::from_bool(enabled),
            16=>JsValue::from_f64(0.0),
            native=>JsValue::from_object(alloc_external_native_fn(vm,&name,mod_id,native as u16)
                .map_err(|_| format!("OOM allocating tui.hot.{name}"))?),
        };
        set_prop(vm,r_hot_obj,&name,val).map_err(|_|format!("failed setting tui.hot.{name}"))?;
    }
""")

def status(code):
    code=replace_between(code, "impl Default for ReloadStatus {", "#[derive(Clone, Debug, Default)]\npub struct ReloadResult",
                         Path("oracle/adapter/status.rs").read_text())
    code=replace_between(code, "    let status = ReloadStatus {","    HOT_CTX.with(|c| {",
                         "    let status = DeliveredStatus::install(enabled);")
    code=replace_between(code, "            let enabled_flag = val", "            HOT_CTX.with(|c| {", """
            let tag=match val.as_bool() {
                Some(false)=>2,
                Some(true)=>3,
                None if val.is_undefined()=>0,
                None if val.is_null()=>1,
                None=>4,
            };""")
    for old,new,count in [
        ("    status: ReloadStatus,\n    r_hot_obj:", "    status: DeliveredStatus,\n    r_hot_obj:", 1),
        ('.status.clone()', '.status.view()', 1),
        ('ctx.status.auto_reload = enabled_flag;', 'ctx.status.edit(3,tag); let enabled_flag=ctx.status.words[2]!=0;', 1),
        ('ctx.status.overlay = mode;', 'ctx.status.edit(4,mode as u64); let mode=ctx.status.overlay();', 1),
        ('ctx.status.generation=ctx.session[3];', 'ctx.status.edit(1,ctx.session[3]);', 2),
        ('ctx.status = status.clone();', 'ctx.status.deliver(&status);', 1),
    ]:
        assert code.count(old)==count,(old,code.count(old))
        code=code.replace(old,new)
    return code

def native(code):
    # The VM supplies raw object tags and executes the selected conversion.
    for name in ("onCommit", "dispose", "onStatus"):
        check = f'''            if !cb.is_object() {{
                return Err(make_err(vm, "tui.hot.{name}(cb) requires a function"));
            }}'''
        assert code.count(check) == 1
        code = code.replace(check, "            admit(vm, op, cb.is_object())?;")
    for message, n in [
        ("tui.hot.state(key, init) requires a function", 1),
        ("timer native not installed", 1),
        ("hot reload disabled in release build", 2),
    ]:
        old = f'make_err(vm, "{message}")'
        assert code.count(old) == n
        code = code.replace(old, "missing(vm, op)")
    code = replace_between(code, "        OP_HOT_SET_OVERLAY => {", "            let mode = OverlayMode::parse_strict",
                           """        OP_HOT_SET_OVERLAY => {
            let raw = to_string_val(vm, args.first().copied().unwrap_or(JsValue::UNDEFINED))
                .map_err(|_| missing(vm, op))?;""")
    return code + "\n" + Path("oracle/adapter/native.rs").read_text()
