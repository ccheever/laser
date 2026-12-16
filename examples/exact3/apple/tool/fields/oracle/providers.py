"""Select whole declarations in the lead's provider order, only in scratch."""
from pathlib import Path
import re,shutil

roots = """at_simulator_launch at_simulator_tree at_emit_control_hooks at_selection_slider
at_selection_native_hints at_selection_select_control at_selection_native
at_selection_literal_string at_selection_field_submit at_selection_field_completion
at_devices_same at_devices_prefix at_devices_allocate at_devices_parse at_devices_member at_devices_has base_find base_validate base_digits""".split()

def providers(work):
    files=[]
    for group in ("controls","selection","devices"):
        folder=Path("..")/group
        for name in (folder/"order").read_text().splitlines():
            path=(folder/name).resolve()
            if path not in files: files.append(path)
    base=Path("../../../base/snapshot")
    last=max((p for p in base.iterdir() if p.name.isdigit()),key=lambda p:int(p.name))
    print("base",last.name,flush=True)
    blocks={}
    copied=[Path("vendor/base",name+".lsrk") for name in ("text","cursor","ascii","number","radix","fields","pull","json")]
    for path in copied:
        if path.read_bytes()!=(last/path.name).read_bytes(): raise ValueError("stale base "+path.name)
    files=copied+files
    for path in files:
        source=path.read_text()
        for m in re.finditer(r"^(?:@export_abi\n)?(?:pub )?(?:record|const|fn|sum) (\w+)\b[^\n]*(?:\n+(?:\t|  )[^\n]*)*",source,re.M):
            blocks.setdefault(m[1],m[0])
    used=set()
    todo=roots.copy()
    while todo:
        name=todo.pop()
        if name in used: continue
        used.add(name)
        code=re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*','',blocks[name])
        todo.extend(x for x in re.findall(r'\b\w+\b',code) if x in blocks and x not in used)
    return "\n\n".join(block for name,block in blocks.items() if name in used)+"\n"

def fixture():
    body=Path("../devices/oracle/observations.lsrk").read_text()
    start=body.index("fn at_devices_diagnostic(")
    cmp=Path("../devices/candidates.lsrk").read_text()
    cmp=cmp[cmp.index("fn at_devices_cmp("):]
    helpers=Path("../devices/oracle/fixtures.lsrk").read_text().split("// Captured triples")[0]
    return body[start:body.index("\n\n",start)]+"\n"+cmp.split("\n\n")[0]+"\n"+helpers
