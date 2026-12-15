"""Reproduce the supplemental kmutate trials in isolated scratch copies."""
from collections import Counter
import csv
from pathlib import Path
import shlex
import shutil
import subprocess
from tempfile import TemporaryDirectory

TRIALS = {"traits": 107, "utf16": 108, "hints": 114, "reconcile": 248}


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def key(row):
    return tuple(row[name] for name in ("file", "line", "was", "became"))


def run(root, work, name, n):
    # A changed binary search can loop forever. Bound each child by CPU
    # time so load on the shared machine does not eat into the allowance.
    test = f'ulimit -t 15 && CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./check.sh replay {name}'
    dest = work / f"{name}.tsv"
    cmd = ["kmutate", f"lead/{name}.lsrk", "--root", ".", "--run", test,
           "--jobs", "2", "--max", str(n), "--out", str(dest)]
    print("+", shlex.join(cmd), flush=True)
    with TemporaryDirectory(dir=work) as tmp:
        for folder in ("lead", "vendor", "oracle"):
            shutil.copytree(root / folder, Path(tmp) / folder)
        (Path(tmp)/"delta").mkdir()
        shutil.copy2(root/"delta/rgba.lsrk",Path(tmp)/"delta")
        for file in ("types.lsrk", "check.sh"):
            shutil.copy2(root / file, tmp)
        dest.unlink(missing_ok=True)
        result = subprocess.run(cmd, cwd=tmp)
    trials = rows(dest)
    assert result.returncode == int(any(t["result"] == "SURVIVED" for t in trials))
    return trials


def review(root, work, fresh):
    known = rows(root / "mutation-survivors.tsv")
    assert all(r["reason"].strip() for r in known)
    assert set(TRIALS) == {p.stem for p in (root / "lead").glob("*.lsrk")}
    found = Counter()
    summary = {}
    for name, n in TRIALS.items():
        trials = run(root, work, name, n) if fresh else rows(root / f"oracle/{name}.tsv")
        assert len(trials) == n
        lines = (root / f"lead/{name}.lsrk").read_text().splitlines()
        for row in trials:
            assert row["file"] == f"lead/{name}.lsrk"
            assert lines[int(row["line"])-1].strip() == row["source"]
            assert row["result"] in ("refused", "SURVIVED")
            if row["result"] == "SURVIVED":
                found[key(row)] += 1
        refused = sum(r["result"] == "refused" for r in trials)
        summary[name] = dict(tried=n, refused=refused, equivalent=n-refused)
    expected = Counter(map(key, known))
    if found != expected:
        raise RuntimeError(f"unexplained {found-expected}, no longer present {expected-found}")
    return summary
