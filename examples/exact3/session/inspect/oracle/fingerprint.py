"""Content provenance for sampled mutants. Never re-label an old sweep."""
from hashlib import sha256
from pathlib import Path
import json
import os
import sys


def fingerprint(name):
    paths = [Path(name+".lsrk"), Path("../types.lsrk"), Path("sources.order"),
             Path("oracle/render.py"), Path("oracle/state.lsrk"), Path("oracle/positions.json"),
             Path("oracle/sweep.py"), Path("oracle/wasm.js"), Path("oracle/run.py")]
    paths.extend(Path("oracle").glob("*.jsonl"))
    paths.extend(Path("oracle").glob("test*.lsrk"))
    paths.extend(Path("vendor").rglob("*"))
    paths.extend(Path(p) for p in Path("sources.order").read_text().splitlines())
    files = {str(p): sha256(p.read_bytes()).hexdigest() for p in sorted(set(paths)) if p.is_file()}
    return {"compiler": os.environ["K_PIN"], "files": files}


if __name__ == "__main__":
    for name in sys.argv[1:]:
        path = Path("oracle/mutations", name+".tsv")
        result = fingerprint(name)
        result["sweep"] = sha256(path.read_bytes()).hexdigest()
        path.with_suffix(".json").write_text(json.dumps(result, indent=2)+"\n")
