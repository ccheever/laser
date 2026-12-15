"""Repeat the coordinator's independent mutation sample in a scratch copy."""
import csv
import os
from pathlib import Path
import subprocess
from workspace import OUT


def summary(folder):
    with open("mutation-survivors.tsv") as f:
        accepted = {}
        for row in csv.DictReader(f, delimiter="\t"):
            key = tuple(row[k] for k in ("file","line","was","became"))
            assert row["equivalence"] and key not in accepted
            accepted[key] = row["equivalence"]
    seen, refused, results = set(), 0, []
    for path in sorted(Path("core").glob("*.lsrk")):
        with (folder / (path.stem + ".tsv")).open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert len(rows) == 40, path
        source = path.read_text().splitlines()
        for row in rows:
            assert row["file"] == str(path)
            assert source[int(row["line"])-1].strip().startswith(row["source"]), row
            assert row["result"] in ("refused", "SURVIVED"), row
            key = tuple(row[k] for k in ("file","line","was","became"))
            if row["result"] == "SURVIVED":
                assert key in accepted, row
                seen.add(key)
            else:
                refused += 1
            results.append([*key, row["result"]])
    assert seen == set(accepted), set(accepted) - seen
    with (folder / "kmutate.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(["file","line","was","became","result"])
        out.writerows(results)
    print(f"{len(results)} seeded, {refused} refused, {len(results)-refused} equivalent")


if __name__ == "__main__":
    base = OUT / "mutations"
    base.mkdir(exist_ok=True)
    for path in sorted(Path("core").glob("*.lsrk")):
        cmd = "python3 -B oracle/mutation.py " + path.stem
        if os.environ.get("LANE_ROOT"):
            cmd = '. "$LANE_ROOT/lane-env.sh" && ' + cmd
        result = base / (path.stem + ".tsv")
        result.unlink(missing_ok=True)
        proc = subprocess.run(["kmutate", path, "--root", ".", "--run", cmd, "--max", "40",
                               "--seed", "1", "--out", result])
        # kmutate returns 1 when the copy passed with a seeded fault.
        if proc.returncode not in (0, 1) or not result.is_file():
            raise RuntimeError(f"failed to sample {path}, exit {proc.returncode}")
    summary(base)
