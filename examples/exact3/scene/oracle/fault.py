"""Replay committed inputs for the implementation under kmutate."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from join import src,modules

groups={
    "authored_inert_work":"visits",
    "bytes":"keys exgl", "revision":"keys", "reorder_payload":"payload",
    "pixel_grid":"frames placements", "symbol":"styles", "walk_stub":"roles",
    "producer":"trace", "presented_stack":"positions", "entry_index":"tabs navigation",
    "exgl":"exgl", "record_layout":"layouts", "codegen_layout":"layouts emit",
    "layout_source":"emit", "wire_source":"motion_source exgl_source shadow_source",
    "motion_source":"motion_source", "shadow_source":"shadow_source","exgl_source":"exgl_source",
    "sides":"apply", "read":"tabs apply", "publication":"publication", "snapshot":"apply refresh", "shadow":"wire",
    "motion":"wire","row_pairs":"pairs image_pairs", "native_build":"traits",
    "debug_table":"ui", "native_source":"ui", "tier":"tiers", "vector_build":"features catalogue","text":"rich measure",
}

def replay(module):
    # Compile the actual transitive declarations of the selected tests,
    # including private tests inside the implementation under examination.
    units={}
    selected=set()
    for part in modules+["oracle/boundaries","oracle/replay"]:
        source=(src/(part+".lsrk")).read_text()
        defs=list(re.finditer(r"^(?:@export_abi\n)?(?:pub )?(?:fn|const|record) (\w+)", source, re.M))
        for i,m in enumerate(defs):
            name=m[1]
            assert name not in units
            units[name]=source[m.start():defs[i+1].start() if i+1<len(defs) else len(source)]
            if name=="test_scene_boundary_"+module or part==module or (module=="pixel_grid" and part=="pixel_grid_tests"):
                selected.add(name)
    wrappers=[]
    for group in groups[module].split():
        data=(src/"oracle/vectors"/(group+".bin")).read_bytes()
        literal="".join(f"\\x{byte:02x}" for byte in data)
        selected.add("scene_replay_"+group)
        wrappers.append(f'@export_abi\nfn test_scene_vector_{group}() -> bool:\n\tfacets no_gc, fuel\n\treturn scene_replay_{group}(b"{literal}")\n')
    todo=list(selected)
    while todo:
        body=units[todo.pop()]
        mentions=set(re.findall(r'\b\w+\b',re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*','',body)))
        more=(mentions & units.keys())-selected
        selected.update(more)
        todo.extend(more)
    return "\n".join([v for k,v in units.items() if k in selected]+wrappers)

if __name__=="__main__":
    with tempfile.TemporaryDirectory() as work:
        Path(work,"fault.lsrk").write_text(replay(sys.argv[1]))
        sys.exit(subprocess.run([os.environ["LASER"],"test","fault.lsrk"],cwd=work).returncode)
