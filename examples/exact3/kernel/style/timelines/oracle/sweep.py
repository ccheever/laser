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
        "shapes/shape.lsrk", "shapes/corner.lsrk", "shared/linked/animation.lsrk", "shared/linked/arc_ranges.lsrk", "vendor/base/snapshot/007/text.lsrk",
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
    retained = {}
    if cache.exists():
        record = json.loads(cache.read_text())
        for name, result in record["results"].items():
            previous = record.get("retained_inputs", {}).get(name, record["inputs"])
            # A shared join can change while this module and its committed
            # input vectors do not. Preserve the original receipt in that case.
            if all(previous.get(k) == hashes[k] for k in
                   ("compiler", str(group/name), str(oracle/"vectors.txt"))):
                results[name] = result
                if previous != hashes:
                    retained[name] = previous
    def save():
        data = dict(inputs=hashes, retained_inputs=retained, results=results)
        cache.write_text(json.dumps(data, indent=2)+"\n")
    save()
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
            save()
    return results


if __name__ == "__main__":
    sweep()
