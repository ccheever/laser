"""Independently mutate the edit modules against the committed replay."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

group = Path("edit")
files = (group / "JOIN.txt").read_text().splitlines()
summary = group / "oracle/mutation-audit.json"
table = group / "oracle/mutation-audit.tsv"
# check.sh has already chosen the toolchain; kmutate passes the environment on.
command = "python3 edit/oracle/check_edit.py mutate"
MAX = 40  # at most 40 faults a file in one pass
JOBS = os.environ.get("FORMA_EDIT_AUDIT_JOBS", "2")


def key(row):
    return tuple(row[k] for k in ("file", "line", "was", "became"))


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def validate(rows):
    counts = {}
    for file in files:
        source = group / file
        lines = source.read_text().splitlines()
        cases = [row for row in rows if row["file"] == str(source)]
        assert 0 < len(cases) <= MAX, file
        for row in cases:
            assert lines[int(row["line"]) - 1].strip() == row["source"].strip(), row
            assert row["result"] in ("refused", "SURVIVED"), row
        counts[file] = Counter(r["result"] for r in cases)
    # kmutate names a fault by file, line and text, so two faults on one
    # line with the same text share one reason.
    survived = set(key(r) for r in rows if r["result"] == "SURVIVED")
    explained = read(group / "mutation-survivors.tsv")
    reasons = Counter(key(r) for r in explained if r["reason"].strip())
    # Every survivor of this run has a reason. kmutate's sample moves when
    # the replay changes, so a reason may cover a survivor of an earlier
    # sample; it must still name a line that holds what it mutated.
    assert not survived - set(reasons), survived - set(reasons)
    assert max(reasons.values(), default=1) == 1, reasons
    for r in explained:
        lines = Path(r["file"]).read_text().splitlines()
        assert r["was"] in lines[int(r["line"]) - 1], r
    return counts


def inputs():
    # What a recorded sweep was computed on: the joined K the command
    # builds (every edit file, the shared core and the vendored base it
    # extracts), the replay and its vectors, the command's script and
    # the compiler. A change to any of them makes every sweep stale.
    sys.path.insert(0, str(Path("oracle").resolve()))
    from production import assembly, sources
    digest = hashlib.sha256()
    for part in (assembly(sources("edit")).encode(),
                 *(Path(p).read_bytes() for p in ("edit/oracle/replay.lsrk", "edit/oracle/edit.txt",
                                                  "edit/oracle/guards.txt", "edit/oracle/check_edit.py",
                                                  "oracle/design.py"))):
        digest.update(hashlib.sha256(part).digest())
    pin = os.environ.get("K_PIN") or os.environ.get("LASER_PIN") or ""
    assert pin, "K_PIN names the compiler a sweep ran under"
    digest.update(pin.encode())
    return dict(compiler_pin=pin, inputs_sha256=digest.hexdigest(),
                files={f: hashlib.sha256((group / f).read_bytes()).hexdigest() for f in files})


def recorded():
    rows = read(table)
    saved = json.loads(summary.read_text())
    assert validate(rows) == saved["counts"]
    now = inputs()
    stale = sorted(f for f in files if saved["inputs"]["files"].get(f) != now["files"][f])
    assert not stale and saved["inputs"] == now, (
        "the recorded sweep was computed on other K, vectors or compiler; rerun ./check.sh audit", stale)
    return dict(command="./check.sh audit", compiler_pin=now["compiler_pin"],
                inputs_sha256=now["inputs_sha256"], seeded=len(rows),
                refused=sum(r["result"] == "refused" for r in rows),
                equivalent=sum(r["result"] == "SURVIVED" for r in rows),
                table_sha256=hashlib.sha256(table.read_bytes()).hexdigest())


def main():
    out = Path(os.environ["CARGO_TARGET_DIR"]) / "forma-edit-audit"
    out.mkdir(exist_ok=True, parents=True)
    selected = sys.argv[1:] or files
    for file in selected:
        if file == "collect":
            continue
        assert file in files
        with TemporaryDirectory(dir=out) as directory:
            target = Path(directory) / (file + ".tsv")
            # The command is the cheapest stage that refuses a fault: it
            # joins the K and replays the committed vectors in one release
            # build, with no Rust build and no generated inputs, and stops
            # at the first failing test. No cheaper --fast stage exists.
            result = subprocess.run(["kmutate", group / file, "--root", ".", "--run", command,
                                     "--max", str(MAX), "--seed", "1", "--jobs", JOBS,
                                     "--timeout", "600", "--out", target])
            assert result.returncode in (0, 1) and target.is_file()
            target.replace(out / target.name)
            (out / (file + ".inputs")).write_text(inputs()["inputs_sha256"])
    rows = []
    current = inputs()["inputs_sha256"]
    for file in files:
        assert (out / (file + ".inputs")).read_text() == current, (file, "swept on other inputs")
        for row in read(out / (file + ".tsv")):
            del row["seconds"]
            rows.append(row)
    counts = validate(rows)
    with table.open("w") as f:
        writer = csv.DictWriter(f, fieldnames=rows[0], delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    summary.write_text(json.dumps(dict(counts=counts, inputs=inputs()), indent=2) + "\n")
    print(recorded())


if __name__ == "__main__":
    main()
