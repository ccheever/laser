"""Recheck only changed inputs. Keep the exact copied files with the compiler identity."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

group = Path("timelines")
oracle = group / "oracle"
modules = (group / "SOURCES.txt").read_text().splitlines()
deps = ["oracle/focus.py", "oracle/wasm.mjs", "types.lsrk", "words.lsrk", "ratio.lsrk",
        "shapes/shape.lsrk", "shapes/corner.lsrk", "vendor/base/snapshot/007/text.lsrk",
        "vendor/base/snapshot/007/libm/integral.lsrk"]
deps += ["vendor/num/"+name+".lsrk" for name in "records decimal writer lib digits text utf8".split()]
files = [Path(s) for s in deps] + [group / s for s in modules + ["SOURCES.txt"]]
files += [oracle / name for name in ["run.py", "replay.lsrk", "vectors.txt", "sweep.py"]]
replay = "python3 -B timelines/oracle/run.py"


def sweep():
    hashes = {str(f): hashlib.sha256(f.read_bytes()).hexdigest() for f in files}
    hashes["compiler"] = os.environ["K_PIN"]
    cache = oracle / "sweep.json"
    results = {}
    if cache.exists():
        record = json.loads(cache.read_text())
        if record["inputs"] == hashes:
            results = record["results"]
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
        root = Path(tmp) / "style"
        for f in files:
            (root/f).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(f, root/f)
        for module in modules:
            if module in results:
                continue
            cmd = ["kmutate", str(group/module), "--root", ".", "--max", "40", "--jobs", "2",
                   "--fast", replay+" --wasm", "--run", replay]
            out = Path(tmp) / "result.tsv"
            result = subprocess.run(cmd+["--out", str(out)], cwd=root, capture_output=True, text=True)
            print(module, result.stdout, result.stderr, flush=True)
            assert result.returncode in (0, 1) and out.exists(), result
            results[module] = dict(command=cmd, lines=out.read_text().splitlines())
            cache.write_text(json.dumps(dict(inputs=hashes, results=results), indent=2)+"\n")
    return results


if __name__ == "__main__":
    sweep()
