"""Force the shared allocator's documented exhaustion return at the call site."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
env = os.environ
env["BAKE_CLI"] = str(root.parent)
tmp = Path(env["CARGO_TARGET_DIR"]) / "cli-bake"
tmp.mkdir(exist_ok=True, parents=True)
with tempfile.TemporaryDirectory(dir=tmp) as path:
    dest = Path(path) / "bake"
    env["TMPDIR"] = path
    shutil.copytree(root, dest)
    projection = dest / "projection.lsrk"
    original = projection.read_text()
    call = "\t\tresult=cli_view_site_add("
    guard = "if result==0: return -1"
    assert original.count(call) == original.count(guard) == 1
    # A u32 byte loan cannot carry 2^32 sites. Change only the local
    # builder counter before the real call, leaving the provider intact.
    exhausted = original.replace(call, "\t\tbuilder.next_id=4294967295\n" + call)
    for name, body in [("control", exhausted), ("fault", exhausted.replace(guard, "if false: return -1"))]:
        projection.write_text(body)
        (dest / "oracle/wasm.js").write_text("""
const fs=require('node:fs')
const w=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('bake.wasm'))).exports
const p=w.memory.grow(1)*65536
const d=new DataView(w.memory.buffer)
for(const [i,x] of [p+16,20,p+36,32,1,7,0,0,0].entries())d.setUint32(p+4*i,x,true)
require('node:assert/strict').equal(w.laser_cli_bake_projection(p,p+8,p+72),0)
console.log("allocation return",Number(d.getBigInt64(p+72,true)))
""")
        run = subprocess.run(["./oracle/audit.sh"], cwd=dest, capture_output=True, text=True)
        assert not run.returncode, run.stdout + run.stderr
        value = int(run.stdout.split("allocation return ")[1])
        print(name, value)
        assert value == (-1 if name == "control" else 16)
