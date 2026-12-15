"""Apply both adapters to one disposable checkout and one K archive."""
from pathlib import Path
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys

from adapter import overlay


def install_selection(tool):
    adapter = Path("selection/oracle/adapter")
    # Replace only the ported functions. The original private test
    # modules and inline assertions remain in their source locations.
    for shim, rust in [("queries.rs", "selection.rs"), ("canvas.rs", "selection/canvas.rs")]:
        target = tool / "src" / rust
        source = target.read_text()
        functions = (adapter / shim).read_text().strip()
        if shim == "canvas.rs":
            functions += "\n\n" + (adapter / "canvas_live.rs").read_text().strip()
            source += "\n" + (adapter / "draw.rs").read_text()
        for body in functions.split("\n\n"):
            signature = re.match(r"(?:pub(?:\(crate\))? )?fn \w+\(", body)[0]
            start = source.index(signature)
            end = source.index("\n}", start) + 2
            source = source[:start] + body + source[end:]
        if shim == "queries.rs":
            source += "\nmod at_views;\n" + (adapter / "conflicts.rs").read_text()
            a = source.index("    plan.nodes\n",source.index("pub(crate) fn style_refusals_for_product("))
            setup = """    let at_columns=at_views::project(plan);
    let at_fields: Vec<_> = plan.types.iter().map(|t|t.fields.len).collect();
    let mut at_code=vec![0;plan.code.len()*4];
    let mut at_stack=vec![0;plan.code.len()];
"""
            source = source[:a] + setup + source[a:]
            a = source.index("            let gesture =",source.index(setup))
            b = source.index("            let is_input =",a)
            source = source[:a] + """            let at_flags=pan_conflict(plan,&at_columns,&at_fields,i,canvas,&mut at_code,&mut at_stack);
            let gesture=at_flags&1!=0;
            let reorder_handle=at_flags&2!=0;
            let competing_pan=at_flags&4!=0;
""" + source[b:]
            source += "\n" + (adapter / "glyph.rs").read_text()
            a = source.index("    let vectors =",source.index("pub(crate) fn style_refusals_for_product("))
            b = source.index(setup,a)
            c = source.index("                    let conflicts =",b)
            d = source.index("                    let (name, carried) =",c)
            pre = source[b:c].replace("!vectors.contains(&(*i as u32))","at_scope[*i]&1==0")
            pre = pre.replace("            let is_input =", "            let related=at_scope[i]&2!=0;\n            let is_input =")
            source = source[:a] + "    let at_scope=style_scope(plan,tier2);\n" + pre + """
                    let conflicts=related && (id==StyleId::Hyphens as u32 ||
                                               id==StyleId::TextBoxTrim as u32);
""" + source[d:]
            source += "\n" + (adapter / "handles.rs").read_text()
            source = source.replace(".chain(exact_core_plan::presentation::invalid_handles(plan))",
                                    ".chain(invalid_handles(plan))")
        target.write_text(source)
    for name, filename in [("fields.rs","fields.rs"), ("views.rs","at_views.rs")]:
        shutil.copyfile(adapter / name, tool / "src/selection" / filename)


def check():
    folder = overlay.work / "joined"
    subprocess.run([sys.executable, "-B", "oracle/workspace.py"], check=True)
    shutil.copyfile(folder / "abi/apple_join.rs", folder / "abi/apple_tool.rs")
    previous = os.environ["AT_WORK"]
    os.environ["AT_WORK"] = str(folder)
    try:
        overlay.install(folder)
        install_selection(overlay.tool)
        spec = importlib.util.spec_from_file_location("field_probe", "selection/oracle/adapter/probe.py")
        probe = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(probe)
        traces = probe.verify()
        (folder / "field-probe.json").write_text(json.dumps(traces, indent=2)+"\n")
        results = [
            overlay.test("exact-apple-tool", ["selection::", "build::swift_hooks::"], "joined/tool.log"),
            overlay.test("exact-macos", [], "joined/macos.log"),
        ]
    finally:
        os.environ["AT_WORK"] = previous
    return results

if __name__=="__main__":
    stats = check()
    (overlay.work / "joined/results.json").write_text(json.dumps(stats,indent=2)+"\n")
    raise SystemExit(int(any(row["exit"] for row in stats)))
