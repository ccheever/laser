from pathlib import Path
import os, re, shutil

def replace_between(src,begin,end,body):
    a=src.index(begin)
    b=src.index(end,a+len(begin))
    return src[:a]+body+"\n\n"+src[b:]

def install(crate,tmp):
    src=crate/"src"
    lib=src/"lib.rs"
    lib.write_text(lib.read_text()+'\n#[allow(unused_imports)]\nmod tui_abi { include!(env!("TUI_ABI")); }\n')
    os.environ["TUI_ABI"] = str(tmp/"tui.rs")
    (crate/"build.rs").write_text("""
fn main() {
    let path=std::env::var("TUI_ABI").unwrap();
    let dir=std::path::Path::new(&path).parent().unwrap();
    println!("cargo:rustc-link-search=native={}",dir.display());
    println!("cargo:rustc-link-lib=static=tui");
    println!("cargo:rerun-if-changed={}/libtui.a",dir.display());
}
""")
    reload=src/"reload.rs"
    code=reload.read_text()
    code=code.replace('#[cfg(feature = "dev-reload")]\nuse std::collections::VecDeque;', "use crate::tui_abi::ffi;")
    code=replace_between(code,'#[cfg(feature = "dev-reload")]\npub struct GenerationRing',
                         '/// Portable non-blocking',Path("oracle/adapter/ring.rs").read_text())
    from adapter.hot import hot
    reload.write_text(shape(hot(metrics(labels(code)))))
    with (crate/"examples/harvest.rs").open("a") as out:
        out.write('\n#[allow(unused_imports)] mod tui_abi { include!(env!("TUI_ABI")); }\n')
    shutil.copyfile("oracle/adapter/wake.rs",src/"wake.rs")

def count(output):
    totals = re.findall(r"test result: ok\. (\d+) passed",output)
    assert totals and sum(map(int,totals))
    return sum(map(int,totals))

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
