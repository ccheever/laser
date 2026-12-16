"""Run a kmutate copy against the relevant committed vectors in WebAssembly."""
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile
from tree import orphan_source

modules = {
    (1,20): ["vendor/layout/api/shared", "types", "templates","oracle/columns_replay"],
    (2, 3): ["table"],
    (4, 5, 6, 7, 26): ["leaf", "terminal", "inline", "modal"],
    (8,): ["math"],
    (9, 10, 24): ["oracle/poll_replay","vendor/base/text", "text_edit", "windows", "oracle/text_replay", "oracle/text_audit"],
    (18,22,25): ["vendor/base/text","leaf/reservation","oracle/reservation_replay"],
    (19,21): ["vendor/base/text","leaf/select","oracle/select_replay"],
    (14,23): ["undo","oracle/undo_replay"],
    (11,12,13,15,16,17): ["vendor/layout/api/shared", "vendor/layout/api/core/budget",
        "lib", "unmount", "state", "convert",
        "observations", "flush", "oracle/turn_replay"],
}


def section_source():
    return Path("section_types.lsrk").read_text()+"\n"+Path("section.lsrk").read_text().split("\n",1)[1]

def suite(name, selected=None):
    if name=="section":
        return section_source()+"\n"+Path("oracle/section_replay.lsrk").read_text()
    if name=="sizes":
        import size_cases
        return size_cases.owner_source()+"\n"+size_cases.cases()
    if name in ("linemap","paragraph"):
        from inline_cases import suite as line_suite
        return line_suite()
    ops, files = next((ops, files) for ops, files in modules.items() if name in files)
    body = "\n".join(Path(f+".lsrk").read_text() for f in files)
    if 11 in ops:
        body = orphan_source()+body
    entry, rest = Path("oracle/replay.lsrk").read_text().split("fn cl_case")
    header, *arms = re.split(r"(?=\n\tif op==\d+:|\n\treturn cl_turn_cases)", entry)
    body += "\n"+header
    for arm in arms:
        if (arm.startswith("\n\treturn") and 11 in ops) or any(arm.startswith(f"\n\tif op=={n}:") for n in ops):
            body += arm
    if 11 not in ops:
        body += "\n\treturn 99\n"
    case, *guards = rest.split("pub fn test_cl_")
    body += "\nfn cl_case"+case
    for op, guard in zip([1,2,4,8,8],guards):
        if op in ops:
            body += "pub fn test_cl_"+guard
    for index,line in enumerate(Path("oracle/vectors.txt").read_text().splitlines()):
        row = list(map(int,line.split()))
        if row[0] in ops and (selected is None or row[0] in selected):
            data = struct.pack("<"+"I"*len(row),*row)
            literal = "".join(f"\\x{x:02x}" for x in data)
            body += f'\npub fn test_cl_{index}() -> bool:\n\tfacets fuel\n\treturn cl_case(b"{literal}")\n'
    return body


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as d:
        path = Path(d)/"slice.lsrk"
        path.write_text(suite(sys.argv[1]))
        wasm = path.with_suffix(".wasm")
        subprocess.run([os.environ["LASER"],"build",path,"--target=wasm32",
                        "--release","--lean","--wasm-ld-arg","-zstack-size=1048576","-o",wasm],check=True,stdout=subprocess.DEVNULL)
        subprocess.run(["node","oracle/wasm.cjs",wasm],check=True,timeout=180)
