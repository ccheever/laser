"""Run the separate, deterministic kmutate campaign over committed vectors."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess

modules = sorted(Path("core").glob("*.lsrk"))


def digest():
    paths = modules + [Path("types.lsrk"), Path("oracle/production.py"),
                       Path("oracle/design.py"), Path("oracle/mutate.py")]
    paths += sorted(Path("oracle").glob("*.lsrk")) + sorted(Path("oracle").glob("*.txt"))
    paths += sorted(Path("vendor/base").rglob("*.lsrk"))
    h = hashlib.sha256()
    for p in paths:
        h.update(str(p).encode() + b"\0" + hashlib.sha256(p.read_bytes()).digest())
    return h.hexdigest()


def collect(directory):
    summary = {}
    outcomes = []
    survivors = Counter()
    for src in modules:
        file = directory / (src.stem + ".tsv")
        rows = list(csv.DictReader(file.open(), delimiter="\t"))
        counts = Counter(row["result"] for row in rows)
        assert sum(counts[k] for k in ("refused", "SURVIVED", "timeout")) == len(rows) == 40, (src, counts)
        lines = src.read_text().splitlines()
        for row in rows:
            assert row["file"] == str(src), row
            assert row["source"].strip() == lines[int(row["line"])-1].strip(), row
            row.pop("seconds")
            outcomes.append(row)
            if row["result"] == "timeout":
                # Removing the skip in forma_words repeats the same space.
                # The formatter mutant loops at EOF. No other timeouts
                # have been diagnosed.
                assert (src.name, row["source"].strip(), row["was"], row["became"]) in {
                    ("fmt.lsrk", "while at<src.len:", "<", "<="),
                    ("lex.lsrk", "if s[at]==32:", "s[at]==32", "false"),
                }, row
            if row["result"] == "SURVIVED":
                survivors[(row["file"], row["line"], row["was"], row["became"])] += 1
        summary[str(src)] = dict(seeded=40, refused=counts["refused"], equivalent=counts["SURVIVED"], timeout=counts["timeout"])
    reasons = list(csv.DictReader(open("mutation-survivors.tsv"), delimiter="\t"))
    explained = Counter((r["file"], r["line"], r["was"], r["became"]) for r in reasons if r["reason"])
    assert survivors == explained, (survivors-explained, explained-survivors)
    with open("oracle/mutation-audit.tsv", "w") as stream:
        writer = csv.DictWriter(stream, fieldnames=outcomes[0].keys(), delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(outcomes)
    result = {"command": "./check.sh audit", "source_sha256": digest(), "seed": 1, "modules": summary}
    Path("oracle/mutation-audit.json").write_text(json.dumps(result, indent=2)+"\n")
    print(json.dumps(summary))


if __name__ == "__main__":
    out = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "forma-audit"
    out.mkdir(exist_ok=True, parents=True)
    for module in modules:
        cmd = ('if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; '
               'then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/mutate.py ' + module.stem)
        path = out / (module.stem + ".tsv")
        if path.exists():
            path.unlink()
        run = subprocess.run(["kmutate", module, "--root", ".", "--run", cmd, "--seed", "1",
                              "--max", "40", "--timeout", "25", "--jobs", "1", "--out", path])
        if run.returncode not in (0,1) or not path.exists():
            raise RuntimeError(f"kmutate failed for {module}")
    collect(out)
