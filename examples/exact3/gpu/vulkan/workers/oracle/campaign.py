"""A scratch-only cache of successful sweeps, bound to the exact mutation inputs."""
from pathlib import Path
import hashlib
import json
import os

def key(name, folder, args):
    paths = [Path(name+".lsrk")]
    if name=="compiler_owner":
        paths.extend(map(Path,["compiler.lsrk","handoff.lsrk","warm_queue.lsrk","oracle/initial.in","oracle/owner_check.rs","oracle/owner.py"]))
    elif name!="messages":
        paths.append(folder/(name+".tests"))
    if name.startswith("compiler") or name in ("handoff","warm_queue"):
        paths.extend(folder/(stem+".lsrk") for stem in
                     ("shared","context","prepared","native_result","compile_turn"))
    if name in ("cache","messages"):
        paths.extend([Path("cache.lsrk"),Path("messages.lsrk"),folder/"cache.prefix",folder/"cache.tests"])
    h=hashlib.sha256(json.dumps([os.environ["K_PIN"],args]).encode())
    for path in paths:
        h.update(hashlib.sha256(path.read_bytes()).digest())
    return Path(os.environ["LASER_CACHE_DIR"])/("gv-workers-"+h.hexdigest()+".json")


def historical(name, folder, saved):
    # The lead fingerprint covers the exact K, replay function, test and
    # captures. Bind it to the original compiler and all linked provider bytes.
    h=hashlib.sha256((saved["compiler"]+saved["inputs_sha256"]).encode())
    if name in ("cache","messages"):
        h.update((folder/"cache.prefix").read_bytes())
    signature=h.hexdigest()
    if signature!=json.loads(Path("oracle/historical.json").read_text()).get(name):
        return None
    return dict(saved,archive_sha256=signature)


def radix():
    path,=Path("../vendor/base").glob("*/radix.lsrk")
    root=Path("../../../base/snapshot")
    if not root.exists() and os.environ.get("LANE_ROOT"):
        root=Path(os.environ["LANE_ROOT"])/"laser/examples/exact3/base/snapshot"
    snapshots=sorted(p for p in root.glob("[0-9][0-9][0-9]") if p.is_dir())
    data=path.read_bytes()
    matches=[p.name for p in snapshots if (p/path.name).is_file() and (p/path.name).read_bytes()==data]
    print(path,"matches base",matches,flush=True)
    assert snapshots and snapshots[-1].name in matches,"worker radix differs from current base"
    return data.decode(),dict(sha256=hashlib.sha256(data).hexdigest(),matches=matches)
