"""Require the relevant K assertion to fail on each change to the shared interface."""
import os
from pathlib import Path
import subprocess

work = Path(os.environ["ROUTE_WORK"])
module = (work / "route.lsrk").read_text()
builder = Path("oracle/shared_builder.lsrk").read_text()
scratch = work / "mutations"
scratch.mkdir(exist_ok=True)
(scratch / "shared_import.lsrk").write_bytes((work / "shared_import.lsrk").read_bytes())

seeds = [
    ("S2", "if n<name.len: return 0", "if n<name.len: return 2", "shared_prefix"),
    ("S4", "table.words-text<4", "table.words-text<1", "text_header"),
    ("publication", "if error==0: h[6]=t", "if error!=0: h[6]=t", "typed_check"),
    ("unchecked", "if rtAt(a: t, i: 9, h: h)==0: return empty", "if false: return empty", "shared_unchecked"),
    ("sorted-id", "if cmp==1: return rtInt(a: rtAt(a: index, i: mid*2+1, h: h), h: h)",
     "if cmp==1: return mid", "shared_index"),
    ("local-id", "if rtEq(a: key, b: rtAt(a: names, i: i, h: h), h: h): return i",
     "if rtEq(a: key, b: rtAt(a: names, i: i, h: h), h: h): return position", "shared_index"),
    ("param-id", "if rtIs(a: rtAt(a: names, i: i, h: h), s: name, h: h): return i",
     "if rtIs(a: rtAt(a: names, i: i, h: h), s: name, h: h): return i+1", "shared_index"),
]
for tag, old, new, test in seeds:
    assert module.count(old)==1, tag
    changed = module.replace(old, new)
    (scratch / "route.lsrk").write_text(changed)
    (scratch / "builder.lsrk").write_text(changed + builder)
    target = "builder.lsrk" if test.startswith(("typed","text_header")) else "shared_import.lsrk"
    run = subprocess.run([os.environ["LASER"], "test", target], cwd=scratch, capture_output=True, text=True)
    log = run.stdout + run.stderr
    (scratch / (tag+".log")).write_text(log)
    assert run.returncode!=0 and f"FAIL test_route_{test}:" in log, (tag, log[:600])
    print(tag, "rejected by test_route_"+test, flush=True)
print(len(seeds), "shared mutations refused")
