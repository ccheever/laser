"""A scratch-only cache of successful sweeps, bound to the exact mutation inputs."""
from pathlib import Path
import hashlib
import json
import os

def key(name, folder, args):
    paths = [Path(name+".lsrk")]
    if name=="compiler_owner":
        paths.extend(map(Path,["compiler.lsrk","oracle/initial.in","oracle/owner_check.rs","oracle/owner.py"]))
    elif name!="messages":
        paths.append(folder/(name+".tests"))
    if name.startswith("compiler"):
        paths.extend(folder/(stem+".lsrk") for stem in
                     ("shared","context","prepared","native_result","compile_turn"))
    if name in ("cache","messages"):
        paths.extend([Path("cache.lsrk"),Path("messages.lsrk"),folder/"cache.prefix",folder/"cache.tests"])
    h=hashlib.sha256(json.dumps([os.environ["K_PIN"],args]).encode())
    for path in paths:
        h.update(hashlib.sha256(path.read_bytes()).digest())
    return Path(os.environ["LASER_CACHE_DIR"])/("gv-workers-"+h.hexdigest()+".json")
