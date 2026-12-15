"""Compile production adapters beside the reference, including private Rust items."""
from pathlib import Path
import os
import shutil

def build(run, rust, work, paths, out):
    root = work / "probe"
    src = root / "engine/core-plan/src"
    shutil.copytree(rust / "engine/core-plan/src", src)
    rel = Path("modules/packages/clipboard/src/identity.rs")
    (root/rel).parent.mkdir(parents=True)
    shutil.copyfile(rust/rel, root/rel)
    here = Path(__file__).resolve().parent
    shutil.copytree(here/"adapter", src/"adapter")
    # Leave the original modules untouched. Redirect the adapter's sibling
    # import to its K-backed counterpart in this dual implementation build.
    style = src/"adapter/style_selection.rs"
    style.write_text(style.read_text().replace("crate::display_scope::","crate::k_scope::"))
    with (src/"adapter/display_bridge.rs").open("a") as f:
        f.write('\ninclude!("frames.rs");\n')
    # Observe the real generated ABI, independent of the adapter under test.
    ffi = (work/"abi/display.rs").read_text()
    for name, op in [("cp_display_query","op"),("cp_tier2_carried_style","0")]:
        start = ffi.index("{",ffi.index("pub fn "+name+"("))+1
        ffi = ffi[:start]+f"\ncrate::audit::called({op});\n"+ffi[start:]
    (src/"adapter/display.rs").write_text(ffi)
    bridge = src/"adapter/display_bridge.rs"
    bridge.write_text(bridge.read_text().replace('concat!(env!("DISPLAY_ABI"), "/display.rs")','"display.rs"'))
    for name,fn,mode,answer in [('style_selection','unread_rows',1,'0'),('display_scope','display_in_scope',2,'false')]:
        path = src/"adapter"/(name+".rs")
        s = path.read_text()
        pos = s.index("{",s.index("pub fn "+fn))+1
        path.write_text(s[:pos]+f"\nif crate::audit::bypass({mode}) {{ return {answer}; }}\n"+s[pos:])
    with (src/"lib.rs").open("a") as f:
        f.write("""
#[path="adapter/display_bridge.rs"] mod display_bridge;
#[path="adapter/display_scope.rs"] mod k_scope;
#[path="adapter/style_selection.rs"] mod k_style;
#[path="adapter/tier2.rs"] mod k_tier;
mod audit;
fn main() { audit::probe(); }
""")
    shutil.copyfile(here/"audit.rs",src/"audit.rs")
    shutil.copyfile(here/"grammar.rs",src/"grammar.rs")
    with (src/"style_selection.rs").open("a") as f:
        f.write("""
pub(super) fn audit_flow(p: &Plan, node: &exact_plan::NodesRow) -> bool {
    flow_box(p,node)
}
""")
    # Cargo selects generated admission tables and exact dependency artifacts.
    if not out:
        raise RuntimeError("Cargo did not report exact-core-plan build output")
    os.environ["OUT_DIR"] = str(out)
    deps = ["exact_core_regions","exact_core_eval","exact_core","exact_core_data",
            "exact_plan","exact_num","exact_schema","exact_motion","exact_scene"]
    run(2,"rustc","--edition=2024","-Clto=thin","-Cpanic=abort","-Copt-level=2",
        "-Ccodegen-units=2","@deps","-Lnative=abi",*[f"--extern={k}={paths[k]}" for k in deps],
        src/"lib.rs","-o","audit")
