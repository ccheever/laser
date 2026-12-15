"""Run focused kmutate jobs against the same committed Rust answers."""
import csv
import os
from pathlib import Path
import shutil
import subprocess
import sys
from sources import MODULES, implementation, focused, read


def mutate(name, dest):
    root = dest / name
    root.mkdir(exist_ok=True)
    file = implementation(name)
    shutil.copyfile(file, root / file.name)
    if file.read_text().startswith("from "):
        shutil.copyfile("types.lsrk", root / "types.lsrk")
    prior, cases = focused(name, read("oracle/vectors.txt"))
    (root / "prior.txt").write_text(prior)
    (root / "expected.txt").write_text(cases)
    cmd = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    cmd += f'cat prior.txt {file.name} expected.txt > cases.lsrk && "$LASER" test cases.lsrk'
    report = dest / f"{name}.tsv"
    report.unlink(missing_ok=True)
    p = subprocess.run(["kmutate", file.name, "--root", ".", "--run", cmd, "--out", report], cwd=root)
    assert p.returncode in (0, 1) and report.is_file()


def report(names, dest):
    with open("mutation-survivors.tsv") as src:
        known = {(r["file"], r["line"], r["change"]) for r in csv.DictReader(src, delimiter="\t")}
    rows = []
    failed = []
    for name in sorted(names):
        with (dest / f"{name}.tsv").open() as src:
            results = list(csv.DictReader(src, delimiter="\t"))
        assert results, name
        for row in results:
            assert row["file"] == name + ".lsrk"
            row["file"] = str(implementation(name))
            key = row["file"], row["line"], row["was"] + " to " + row["became"]
            result = row["result"]
            if result != "refused" and (result != "SURVIVED" or key not in known):
                failed.append(key)
            rows.append(row)
    if failed:
        raise SystemExit(str(failed))
    if set(names) == set(MODULES):
        with open("mutation-results.tsv", "w") as out:
            writer = csv.DictWriter(out, ["file", "line", "class", "was", "became", "result"],
                                    delimiter="\t", lineterminator="\n", extrasaction="ignore")
            writer.writeheader()
            writer.writerows(rows)


if __name__ == "__main__":
    dest = Path(os.environ["TMPDIR"]) / "mutations"
    dest.mkdir(parents=True, exist_ok=True)
    names = sys.argv[1:] or MODULES
    for name in names:
        assert name in MODULES
        mutate(name, dest)
    report(names, dest)
