"""Small three-arm replay selected by implementation file for kmutate copies."""
import json
import lzma
import os
from pathlib import Path
import re
import subprocess
import sys
import replay

cases = {
    "interim": ([198], ["cancel", "capacity", "interim_loans", "order"]),
    "walk": ([198], ["walk", "apply", "walk_loans", "hold_limits", "compact"]),
    "canonical": ([46, 108, 227], ["collision", "tree_loans", "ref_sizes"]),
    "canonical_bytes": ([46, 96, 108, 109, 110, 200, 201, 202, 205, 226, 227, 234], ["capacity","sizes"]),
    "receipt": ([109, 110, 111, 113, 197], ["patches", "capacity", "priority", "refusal", "cursor", "last_visit", "pending_slot", "skip_end", "direct_limit"]),
}
stem = sys.argv[1]
ids, private = cases[stem]
vectors = json.loads(lzma.decompress(Path("oracle/vectors.xz").read_bytes()))
source = Path(os.environ["SCENE_PREFIX"]).read_text()
source += "\n".join(Path(f).read_text() for f in Path("SOURCES").read_text().split())
source += Path("oracle/replay.lsrk").read_text() + Path("oracle/private.lsrk").read_text()
source += Path("oracle/fault.lsrk").read_text()
source += replay.tests([vectors[i] for i in ids])[0]
source += replay.root_tests(Path("oracle/roots.txt").read_text().splitlines())
# Compile the transitive callees of these tests only.
fn = re.compile(r"^(?:@export_abi\n)?(?:pub )?fn (\w+)\(.*\n(?:\t.*\n|\n)*",re.M)
keep = {"test_la_scene_"+s for s in private}
keep.update("test_la_scene_trace_"+str(i) for i in range(len(ids)))
if stem=="interim":
    keep.update("test_la_scene_root_"+str(i) for i in range(5))
defs={m[1]:m[0] for m in fn.finditer(source)}
assert keep <= defs.keys()
for name in reversed(defs):
    if name in keep:
        keep.update(re.findall(r"\b(\w+)\(",defs[name]))
Path("fault.lsrk").write_text(fn.sub(lambda m: m[0] if m[1] in keep else "",source))
subprocess.run([os.environ["LASER"],"test","fault.lsrk","--json"],check=True)
