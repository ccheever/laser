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
            a=source.index("    pub(crate) fn for_envelope(",source.index("impl OriginCollection {"))
            b=source.index("\n}",a)
            source=source[:a]+(adapter/"origin_impl.rs").read_text()+source[b:]
            a=source.index("    let open = origin_open(&opened);")
            b=source.index("    Ok(((header, swift), router))",a)
            source=source[:a]+"""    let (c,code)=at_origin_suffix(ClockEntries::for_plan(&opened));
    header.push_str(&c);
    swift.push_str(&code);
"""+source[b:]
            source+="\n"+(adapter/"origin.rs").read_text()
            source += "\nmod at_views;\n"
            for unit in ("conflicts", "glyph", "handles", "blur"):
                source += "\n" + (adapter / (unit + ".rs")).read_text()
            a = source.index("pub(crate) fn style_refusals_for_product(")
            b = source.index("\n}",a)+2
            source = source[:a] + (adapter / "rulings.rs").read_text() + source[b:]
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
            overlay.test("exact-apple-tool", ["build::account_origin::tests::"], "joined/accounts.log"),
            overlay.test("exact-apple-tool", ["--exact", "tests::plain_label_styles_agree_in_per_app_and_stamped_hosts"], "joined/label.log"),
        ]
    finally:
        os.environ["AT_WORK"] = previous
    return results

if __name__=="__main__":
    stats = check()
    (overlay.work / "joined/results.json").write_text(json.dumps(stats,indent=2)+"\n")
    raise SystemExit(int(any(row["exit"] for row in stats)))
