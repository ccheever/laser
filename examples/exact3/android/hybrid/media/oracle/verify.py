"""Group pipeline using the shared builders and recorded per-file sweeps."""
import json
import os
from pathlib import Path
import platform
import runpy
import sys

sys.path.insert(0, str(Path.cwd() / "oracle"))
import group as g
import review
import bridge
import check as c
from receipt import verify_sweeps

config = runpy.run_path(str(g.oracle / "setup.py"))
lean = g.build()
reference = g.harvest()
native = {}
for row in g.metrics.read_text().splitlines():
    label, n, yes, no = row.split()
    assert int(n) == int(yes) + int(no) and min(int(yes),int(no)) > 0
    assert int(n) >= 1_000_000
    native[label] = list(map(int, (n, yes, no)))
assert set(native) == {"video","vector","transform","symbol"}
assert g.trace.read_bytes() == g.vectors.read_bytes(), "inspect changed trace"
extra = json.loads((g.work / "wide.json").read_text())
assert extra["window"] == sum(native[name][0] for name in ("video", "vector", "transform"))
assert extra["projected"] == native["symbol"][0]
assert extra["float_columns"] == 91 and extra["threshold"] == 9
if os.name == "posix" and sys.maxsize > 2**32:
    assert extra["sparse"] == 4
info, src = g.replay()
c.run([c.LASER, "build", "cases.lsrk", "--target=wasm32", "--release", "--lean",
       *config["WASM_TEST_FLAGS"], "-o", "cases.wasm"])
c.run(["node", str(c.ROOT / "oracle/group.js"), g.name, "all"])
adapter = bridge.exercise(c, g.name, config["TARGETS"])
c.release_workspace()
mechanical = review.audit(c,g.name,False)
faults, hashes = verify_sweeps(g.inputs, config, mechanical)
mechanical.update(hashes=hashes)
result = dict(adapter=adapter, mechanical=mechanical, faults=faults, compiler=os.environ["K_PIN"],
              exact3=os.environ["EXACT3_PIN"], rustc=c.run(["rustc","--version"]).strip(),
              host=platform.platform(), reference=reference, native=native, wide=extra,
              inputs=g.inputs, rung1=lean, replay=info, wasm=info["vectors"], commands=c.LOG)
(g.work / "media.json").write_text(json.dumps(result, indent=2) + "\n")
