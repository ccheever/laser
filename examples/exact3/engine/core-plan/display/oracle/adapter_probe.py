"""Compile production adapters beside the reference, including private Rust items."""
from pathlib import Path
import os
import shutil

def instrument(src):
    """Inject a selectable early return in each exposed adapter, in scratch."""
    import re
    entries = []
    for module in ("display_scope", "style_selection", "tier2"):
        file = src / "adapter" / (module + ".rs")
        code = file.read_text()
        names = re.findall(r"^pub(?:\(super\))? fn (\w+)", code, re.M)
        if module == "style_selection":
            names.extend(["covers", "record"])  # Published through OFFSET_BASES.
        for name in names:
            if name in entries:
                raise ValueError(f"duplicate adapter entry {name}")
            entries.append(name)
            test = f'crate::audit::bypass("{name}")'
            if name == "grid_templates":
                # Keep the opaque iterator type. Bypass only the producing call.
                call = "Query::from(a).words(42, 2)"
                assert code.count(call) == 1
                code = code.replace(call, f"(if {test} {{ vec![] }} else {{ {call} }})")
            else:
                signature = re.search(r"\bfn "+name+r"\b", code)
                start = code.index("{", signature.end())+1
                code = code[:start]+f"\nif {test} {{ return Default::default(); }}\n"+code[start:]
        file.write_text(code)
    return entries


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
        f.write((here/"vector.rs").read_text())
    # Observe the real generated ABI, independent of the adapter under test.
    ffi = (work/"abi/display.rs").read_text()
    for name, op in [("cp_display_query","op"),("cp_tier2_carried_style","0")]:
        start = ffi.index("{",ffi.index("pub fn "+name+"("))+1
        end = ffi.index("\n}",start)
        body = ffi[start:end]
        if body.count("Ok(out_ret)") != 1:
            raise RuntimeError(f"unexpected generated binding for {name}")
        result = ("crate::audit::reply(op, out_ret, work, dst)" if op=="op" else
                  "crate::audit::reply(0, u32::from(out_ret), &mut [], &mut []) != 0")
        body = body.replace("Ok(out_ret)",f"crate::audit::called({op});\n    Ok({result})")
        ffi = ffi[:start]+body+ffi[end:]
    (src/"adapter/display.rs").write_text(ffi)
    bridge = src/"adapter/display_bridge.rs"
    bridge.write_text(bridge.read_text().replace('concat!(env!("DISPLAY_ABI"), "/display.rs")','"display.rs"'))
    entries = instrument(src)
    shutil.copyfile(here/"entries.rs",src/"entries.rs")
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
    return entries
