"""Re-run mechanical faults in a copy containing just the field modules."""
import collections
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root.parent / "oracle"))
import sweep

files = [root.parent / p for p in ("types.lsrk", "vendor/scene/bytes.lsrk",
         "vendor/base/text.lsrk", "delta/rgba.lsrk", "oracle/check.py", "check.sh")]
files += [root / "oracle/vectors.txt", *sorted((root / "oracle").glob("*_test.lsrk")),
          *sorted(root.glob("*.lsrk"))]


def identity():
    digest = hashlib.sha256(os.environ["K_PIN"].encode())
    for file in files:
        digest.update(file.name.encode())
        digest.update(file.read_bytes())
    return digest.hexdigest()


def audit(folder, sample=False):
    expected = collections.Counter(sweep.key(r) for r in sweep.rows(root / "mutation-survivors.tsv") if r["file"].startswith("lead/"))
    found = collections.Counter()
    results = {}
    for name in sweep.TRIALS:
        path = folder / (name + ".tsv")
        rows = sweep.rows(path)
        assert rows
        if sample:
            assert len(rows) <= 40
        lines = (root / (name + ".lsrk")).read_text().splitlines()
        for row in rows:
            assert row["file"] == "lead/" + name + ".lsrk"
            assert lines[int(row["line"])-1].strip() == row["source"]
            if row["result"] == "SURVIVED":
                found[sweep.key(row)] += 1
            else:
                assert row["result"] == "refused"
        refused = sum(r["result"] == "refused" for r in rows)
        results[name] = dict(tried=len(rows), refused=refused, equivalent=len(rows)-refused)
    # Full archives must account for every recorded equivalent. A
    # bounded sample can omit an equivalent but cannot add a survivor.
    if sample:
        assert not (found-expected), found-expected
    else:
        assert found == expected, (found-expected, expected-found)
    return dict(results=results, sha256=identity(), compiler=os.environ["K_PIN"])


def run(work):
    folder = work / "mechanical"
    folder.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        base = Path(tmp)
        for file in files:
            dst = base / file.relative_to(root.parent)
            if dst.parent.name == "oracle" and file.parent == root/"oracle":
                dst = base / "oracle" / file.name
            dst.parent.mkdir(exist_ok=True, parents=True)
            shutil.copy2(file, dst)
        for file in (root.parent/"oracle").glob("*.py"):
            shutil.copy2(file, base/"oracle")
        for name in sweep.TRIALS:
            test = ('ulimit -t 25 && CARGO_TARGET_DIR="$KMUTATE_ROOT/target" '
                    './check.sh replay ' + name)
            dest = folder / (name + ".tsv")
            dest.unlink(missing_ok=True)
            cmd = ["kmutate", f"lead/{name}.lsrk", "--root", ".", "--max", "40",
                   "--jobs", "2", "--run", test, "--out", str(dest)]
            print(*cmd, flush=True)
            status = subprocess.run(cmd, cwd=base).returncode
            rows = sweep.rows(dest)
            assert rows and status == int(any(r["result"] == "SURVIVED" for r in rows))
    result = audit(folder, sample=True)
    (folder/"audit.json").write_text(json.dumps(result, indent=2)+"\n")
    return result


if __name__ == "__main__":
    print(run(Path(os.environ["TMPDIR"])))
