"""Run the unedited plain-label test using the lead's K selection and stamp path."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import sys
from . import overlay

def check():
    root = Path.cwd().parent
    work = overlay.work
    joined = work / "joined"
    # Use the same dependency projections and declaration order as the lead.
    command = [sys.executable, "-B", "-c",
               'import sys; sys.path.insert(0,"oracle"); import combined; '
               'combined.build(["controls","diagnostics","selection"])']
    subprocess.run(command, cwd=root, env=dict(os.environ, AT_WORK=str(work)), check=True)
    shutil.copyfile(joined/"libat.a", joined/"libdiag.a")
    bindings = (joined/"abi/apple_join.rs").read_text()
    names = ["style_requests", "stamp_answers", "style_rows"]
    for name in names:
        bindings, changed = re.subn(
            rf"(let st = unsafe .*laser_at_selection_{name}\(.*?;)",
            rf'\1 if st == 0 {{ eprintln!("K completed {name}"); }}', bindings)
        assert changed == 1
    (joined/"labels.rs").write_text(bindings)
    adapter = root / "selection/oracle/adapter"
    tool = overlay.tool
    src = tool / "src"
    shutil.copyfile(root/"vendor/engine/core_plan/bytecode/oracle/adapter/tables.rs",
                    tool/"examples/at_core_tables.in")
    shutil.copyfile(adapter/"views.rs", src/"selection/at_views.rs")
    original = (overlay.reference/"selection.rs").read_text()
    start = original.index("pub(crate) fn style_refusals_for_product(")
    end = original.index("\n}", start)+2
    functions = "\n".join((adapter/(m+".rs")).read_text()
                          for m in ("conflicts","glyph","handles","rulings"))
    lib = (src/"lib.rs").read_text()
    try:
        (src/"selection.rs").write_text(original[:start]+"mod at_views;\n"+functions+original[end:])
        (src/"lib.rs").write_text(lib+"\nuse diag_k as at_bridge;\n")
        flags = ["--lib","--","--exact","tests::plain_label_styles_agree_in_per_app_and_stamped_hosts",
                 "--nocapture"]
        result = overlay.test("exact-apple-tool",flags,"labels.log",joined,joined/"labels.rs")
    finally:
        (src/"lib.rs").write_text(lib)
        (src/"selection.rs").write_text(original)
    log = (work/"labels.log").read_text()
    trace = re.findall(r"K completed (\w+)",log)
    assert result.get("passed")==1 and trace == names*6, trace
    result["completed"]={name:trace.count(name) for name in names}
    result["join"]=command[-1]
    return result
