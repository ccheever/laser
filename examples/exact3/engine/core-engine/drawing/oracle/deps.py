"""One private ABI for the selected dependency declarations."""
from pathlib import Path
import re
import os


def select(part="all",audit=True):
    definitions = {}
    for src in sorted(Path("vendor").rglob("*.lsrk")):
        if audit and "base" in src.parts:
            latest = max(Path(os.environ.get("CE_BASE_SNAPSHOTS","../../../base/snapshot")).glob("[0-9]*"))
            assert src.read_bytes()==(latest/src.name).read_bytes()
            print(src, "snapshot", latest.name)
        for match in re.finditer(r"^(?:pub )?(?:fn|const|record|sum) (\w+)[^\n]*\n(?:[ \t].*\n|\n)*",src.read_text(),re.M):
            definitions.setdefault(match[1],match[0])
    exports = {"cp_surface_resource_reads","canvas_index","cl_active","cl_press","cl_decode_layers"}
    wrapper=Path("oracle/adapter/values.lsrk").read_text()
    if part=="motion": wrapper=""
    if part=="values": exports=set()
    used = set()
    def visit(name):
        if name in used:
            return
        used.add(name)
        for word in re.findall(r"\b\w+\b", definitions[name]):
            if word in definitions:
                visit(word)
    for word in re.findall(r"\b\w+\b", wrapper):
        if word in definitions:
            visit(word)
    for name in exports:
        visit(name)
    return "\n".join(("@export_abi\n" if name in exports else "")+definition
                     for name,definition in definitions.items() if name in used)+"\n"+wrapper


if __name__=="__main__":
    import sys
    Path(sys.argv[1]).write_text(select())
