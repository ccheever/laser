"""Bind the replayed fault reports to the source graph and runtime."""
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parents[2]
folder = root/"window"
manifest = folder/"oracle/mutations.json"

def snapshot():
    files = [
        folder/"join.txt", folder/"check.sh", folder/"oracle/replay.lsrk",
        folder/"oracle/vectors.txt", folder/"oracle/sweep.py",
        root/"types.lsrk", root/"shared/oracle/labels.py",
        root/"vendor/model/tags.lsrk", root/"vendor/scene/bytes.lsrk",
        root/"vendor/location/store.lsrk", root/"vendor/location/study.lsrk",
        *sorted((root/"oracle").glob("*.py")),root/"oracle/group.js",root/"oracle/group.lsrk",
    ]
    for name in (folder/"join.txt").read_text().splitlines():
        path=(folder/name).resolve()
        files.append(path)
        if path.name.endswith("_api.lsrk"):
            files.append(path.with_name(path.name.replace("_api","")))
    return dict(compiler=os.environ["K_PIN"],
                sha256={str(p.relative_to(root)):sha256(p.read_bytes()).hexdigest() for p in files})

if __name__=="__main__":
    version=subprocess.check_output([os.environ["LASER"],"--version"],text=True).strip()
    if f'git={os.environ["K_PIN"]}' not in version.split():
        raise SystemExit("compiler pin mismatch: "+version)
    if sys.argv[1:] == ["record"]:
        manifest.write_text(json.dumps(snapshot(),indent=2,sort_keys=True)+"\n")
    elif json.loads(manifest.read_text()) != snapshot():
        raise SystemExit("mutation inputs have changed. Run ./check.sh audit")
