"""Both forms build from the same schema and must verify the same checks."""
from hashlib import sha256
import json
from pathlib import Path
import re

def counts(path,pattern):
    match=re.search(pattern,Path(path).read_text())
    assert match,path
    return tuple(map(int,match.groups()))

approved,sites,residual=counts("joined.native.log",r"(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual")
assert approved>0 and approved+residual==sites
assert (approved,sites)==counts("graph.verify.log",r"LEAN CHECKED .*?(\d+)/(\d+) sites Lean-certified")
for path in ("graph.native.log","graph.wasm.log","joined.wasm.log"):
    assert (approved,sites)==counts(path,r"LEAN (\d+)/(\d+)")
for path in ("graph_abi/graph.rs","libgraph.a","graph.wasm"):
    assert Path(path).stat().st_size>0
header=Path("graph.lsrk").read_text().splitlines()[0]
prefix='from "syntax_fields.lsrk" import '
assert header.startswith(prefix)
paths=["graph.lsrk", *re.findall(r'^from "([^"]+)" import ',Path("graph.lsrk").read_text(),re.M)]
assert "syntax_fields.lsrk" in paths and "session.lsrk" in paths
result=dict(approved=approved,sites=sites,residual=residual,imports=header[len(prefix):].split(", "),
            sha256={p:sha256(Path(p).read_bytes()).hexdigest() for p in paths},
            commands=["laser verify graph.lsrk --lean --target=native64",
                      "laser build graph.lsrk --release --lean --target=native64 --emit-abi graph_abi --static-lib libgraph.a",
                      "laser build graph.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_known_unit_static --wasm-export laser_cs_scan_raw --wasm-export laser_cs_lex --wasm-export laser_cs_p_action_line --wasm-export laser_cs_p_action"])
Path("graph.json").write_text(json.dumps(result,indent=2)+"\n")
