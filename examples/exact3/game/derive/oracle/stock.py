"""Locate the locked workspace's artifacts without assuming Cargo's directory layout."""
import json, os, subprocess as sp
from pathlib import Path
env = os.environ
game = Path(env["RUST_TREE"]) / "game"
out = Path(env["TMPDIR"])
cmd = ["cargo","build","--release","--locked","--offline","--message-format=json","-p","exact-game-asset"]
art = {}
for line in sp.check_output(cmd, cwd=game, text=True).splitlines():
    obj = json.loads(line)
    if obj["reason"]=="compiler-artifact":
        for name in obj["filenames"]:
            if name.endswith((".rlib",".dylib",".so")):
                art[obj["target"]["name"]]=Path(name)
args = ["rustc","-O","--edition=2021"]
for path in sorted({p.parent for p in art.values()}):
    args.extend(["-L",f"dependency={path}"])
for name in ("exact_game_core","exact_game_asset","exact_game_derive","syn","quote","proc_macro2"):
    args.extend(["--extern",f"{name}={art[name]}"])
(out/"rustc.json").write_text(json.dumps(args))
