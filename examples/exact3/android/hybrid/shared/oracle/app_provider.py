"""Install the engine owner's published registry only in the scratch oracle."""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parents[2]
src = here/"vendor/core/windows"
os.chdir(src)
sys.path.insert(0,str(src/"oracle"))
import build
import integrate

tmp = Path(sys.argv[1]).resolve()
tree = Path(sys.argv[2]).resolve()
original = Path(os.environ["RUST_TREE"]).resolve()
assert tree.is_relative_to(Path(os.environ["CARGO_TARGET_DIR"]).resolve())
assert (tree/"engine").is_symlink() and (tree/"engine").resolve()==original/"engine"
assert (tree/"Cargo.lock").is_symlink() and (tree/"Cargo.lock").resolve()==original/"Cargo.lock"
abi = tmp/"abi"
abi.mkdir(exist_ok=True,parents=True)
report = {}
for name,source,lib in [("windows",build.implementation(),"windows"),("route",build.routing(),"route_k")]:
    path=tmp/(name+".lsrk")
    path.write_text(source)
    for arch,options in (("native",["--emit-abi",abi,"--static-lib",abi/("lib"+lib+".a"),
                                     "--symbol-prefix","ah_app_"+name+"_"]),
                         ("wasm32",["--target=wasm32","-o",tmp/(name+".wasm")])):
        log=subprocess.check_output([os.environ["LASER"],"build",path,"--release","--lean",*options],text=True)
        print(log.splitlines()[0],flush=True)
        counts=re.search(r"LEAN (\d+)/(\d+)",log) or re.search(r"(\d+)/(\d+) CheckIr sites approved",log)
        assert counts,log[:500]
        approved,total=map(int,counts.groups())
        report[name+"_"+arch]=dict(approved=approved,residual=total-approved)
(tmp/"provider.json").write_text(json.dumps(report,indent=2)+"\n")

# The upstream overlay writes its own Cargo.lock and engine manifest.
# Give it a private copy of both before applying it.
inputs=tmp/"inputs"
if inputs.exists():
    shutil.rmtree(inputs)
(inputs/"engine").mkdir(parents=True)
shutil.copyfile(original/"Cargo.lock",inputs/"Cargo.lock")
shutil.copytree(original/"engine/core-engine",inputs/"engine/core-engine")
scratch=integrate.overlay(tmp,inputs,abi)
for path in (original/"engine").iterdir():
    if path.name!="core-engine":
        (scratch/"engine"/path.name).symlink_to(path)
# Use the Android oracle's existing link directory environment in
# the generated build script, including the joined adapter build.
script=scratch/"engine/core-engine/ce-windows/build.rs"
text=script.read_text()
assert 'var("CE_WINDOWS_ABI").unwrap()' in text
script.write_text(text.replace('CE_WINDOWS_ABI','AH_ADAPTER')
                  .replace('var("AH_ADAPTER").unwrap()', 'var("AH_ADAPTER").unwrap()+"/app-provider/abi"'))
(tree/"engine").unlink()
(scratch/"engine").rename(tree/"engine")
(scratch/"Cargo.lock").replace(tree/"Cargo.lock")
