"""Rebuild the audit's pixel fault in scratch and require a behavioral rejection."""
import json
import os
from pathlib import Path
import subprocess
import sys

out = Path.cwd()
here = Path(__file__).resolve().parent
game = out/"integrated/game"
path = game/"core/src/view.rs"
source = path.read_text()
reference = (Path(os.environ["RUST_TREE"])/"game/core/src/view.rs").read_text()
call = "crate::kv::gc_views_pixels(points,self.scale).unwrap()"
answer = "(points * self.scale + 0.5) as u32"
assert reference.count(answer)==1 and source.count(call)==1
target = Path(os.environ["CARGO_TARGET_DIR"])
try:
    path.write_text(source.replace(call,"{ let _k = "+call+"; "+answer+" }"))
    # The call and caller location must still satisfy the ordinary contract.
    subprocess.run([sys.executable,here/"track.py"],check=True,stdout=subprocess.DEVNULL)
    messages = out/"discard.jsonl"
    with messages.open("w") as log:
        proc = subprocess.run(["cargo","build","--offline","--locked","-p","exact-game-core",
                               "--message-format=json"],cwd=game,stdout=log)
    if proc.returncode:
        for record in map(json.loads,messages.read_text().splitlines()):
            if record["reason"]=="compiler-message":
                print(record["message"]["rendered"],file=sys.stderr)
        proc.check_returncode()
    libs = subprocess.check_output([sys.executable,here.parent/"libs.py",messages],text=True).splitlines()
    probe = out/"discard-probe"
    subprocess.run(["rustc","--edition","2021",here/"probe.rs","--extern",
                    "exact_game_core="+str(target/"debug/libexact_game_core.rlib"),*libs,
                    "-Lnative="+str(out),"-o",probe],check=True,
                   env={**os.environ,"CARGO_PKG_NAME":"exact-game-core"})
    result = subprocess.run([sys.executable,here/"bypass.py",probe],capture_output=True,text=True)
    (out/"discard.log").write_text(result.stdout+result.stderr)
    if result.returncode!=1 or result.stderr.strip()!="accepted skip gc_views_pixels":
        raise RuntimeError(("pixel fault was not caught by the skip gate",result))
    assert "gc_views_pixels" in (out/"observed-sites").read_text()
    print("refused discard gc_views_pixels")
finally:
    path.write_text(source)
