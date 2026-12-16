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
    "interim": ([198], ["cancel", "capacity", "interim_loans", "order", "plan_end","plan_suffix","reuse_key","interim_words","plan_words","delta_ends"]),
    "walk": ([198, 358, 359, 360, 361, 365, 366, 367, 368, 505, 506, 507, 508], ["walk", "apply", "walk_loans", "hold_limits", "walk_bounds","walk_range","unwind_prefix", "compact","walk_limits","apply_limits","walk_dirty","geometry_loans","apply_replace","unwind_insert"]),
    "canonical": ([46, 108, 227, 250, 251, 270, 271, 325, 326], ["collision", "tree_loans", "ref_sizes", "empty_break","canon_bounds","canon_tiny"]),
    "canonical_bytes": ([46, 96, 108, 109, 110, 200, 201, 202, 205, 226, 227, 234, 250, 251, 252, 253, 254, 325, 326, 327, 328, 329], ["capacity","sizes", "short_fields","exact_write","bytes_edges","short_patch"]),
    "receipt": ([355, 356, 357, 109, 110, 111, 113, 197, 252, 253, 292, 293, 327, 328], ["patches", "capacity", "priority", "refusal", "cursor", "last_visit", "pending_slot", "skip_end", "direct_limit", "single_side", "again","odd_chunk","reloan","request","request_sizes","row_words","heap_order","job_words","patch_layout","drain","slot_reuse","loan_edges","patch_cases","patched_chunk","published_absent","heap_mixed","shortcut"]),
}
stem = sys.argv[1]
ids, private = cases[stem]
vectors = json.loads(lzma.decompress(Path("oracle/vectors.xz").read_bytes()))
# SCENE_FULL=1 confirms a survivor against every committed vector and test.
full = os.environ.get("SCENE_FULL") == "1"
if full:
    ids = list(range(len(vectors)))
source = Path(os.environ["SCENE_PREFIX"]).read_text()
source += "\n".join(Path(f).read_text() for f in Path("SOURCES").read_text().split())
source += Path("oracle/replay.lsrk").read_text() + Path("oracle/private.lsrk").read_text()
source += Path("oracle/fault.lsrk").read_text() + Path("oracle/regressions.lsrk").read_text()
source += Path("oracle/protocol.lsrk").read_text()
source += replay.tests([vectors[i] for i in ids])[0]
source += replay.root_tests(Path("oracle/roots.txt").read_text().splitlines())
# Compile the transitive callees of these tests only.
fn = re.compile(r"^(?:@export_abi\n)?(?:pub )?fn (\w+)\(.*\n(?:\t.*\n|\n)*",re.M)
keep = {"test_la_scene_"+s for s in private}
keep.update("test_la_scene_trace_"+str(i) for i in range(len(ids)))
keep.update(name for name in re.findall(r"pub fn (test_la_scene_elastic_\d+)", source))
if stem=="interim":
    keep.update("test_la_scene_root_"+str(i) for i in range(5))
defs={m[1]:m[0] for m in fn.finditer(source)}
if full:
    keep = {name for name in defs if name.startswith("test_la_")}
assert keep <= defs.keys()
def closure(roots):
    result = set(roots)
    todo = list(roots)
    while todo:
        calls = set(re.findall(r"\b(\w+)\(",defs[todo.pop()])) & defs.keys()
        todo.extend(calls - result)
        result.update(calls)
    return result


# The unchanged run exercises all selected tests. A mutant needs every
# caller of the changed body. A test outside that closure cannot observe it.
# A changed declaration outside a body still gets the full selected run.
if "SCENE_BASE" in os.environ:
    original = Path(os.environ["SCENE_BASE"]).read_text()
    changed = {m[1] for m in fn.finditer(original) if m[0] != defs.get(m[1])}
    if changed:
        affected = {root for root in keep if changed & closure([root])}
        if affected:
            keep = affected
keep = closure(keep)
Path("fault.lsrk").write_text(fn.sub(lambda m: m[0] if m[1] in keep else "",source))
subprocess.run([os.environ["LASER"],"test","fault.lsrk","--json"],check=True)
