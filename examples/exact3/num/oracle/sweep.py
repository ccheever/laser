"""Bind the formatter's exploratory results to the inputs both stages read."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys

manifest = Path("oracle/text-sweep.json")
result = Path("oracle/text-sweep.tsv")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def identity():
    paths = list(Path().glob("*.lsrk")) + list(Path("oracle").glob("*.lsrk"))
    paths += [p for p in Path("vendor").rglob("*") if p.is_file()]
    paths += [Path("oracle") / name for name in ("trial.sh", "join.sh", "text_fast.py", "results.py")]
    return dict(compiler_pin=os.environ["K_PIN"],
                inputs={str(p): digest(p) for p in sorted(paths)},
                result_sha256=digest(result),
                command="kmutate text.lsrk --root . --fast 'bash oracle/trial.sh text' "
                        "--run 'bash oracle/trial.sh' --max 40 --jobs 1 --timeout 120")


def verified():
    assert json.loads(manifest.read_text()) == identity(), "changed text sweep inputs or results"
    with result.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert 0 < len(rows) <= 40 and all(r["file"] == "text.lsrk" for r in rows)
    assert all(r["result"] in ("SURVIVED", "refused") for r in rows)
    survivors = {tuple(list(r.values())[:4]) for r in rows if r["result"] == "SURVIVED"}
    with open("mutation-survivors.tsv") as f:
        equivalent = {tuple(row[:4]) for row in list(csv.reader(f, delimiter="\t"))[1:] if row[4]}
    assert survivors <= equivalent
    return dict(manifest=str(manifest), manifest_sha256=digest(manifest),
                sampled=len(rows), refused=sum(r["result"] == "refused" for r in rows),
                equivalent=len(survivors))


if __name__ == "__main__":
    if sys.argv[1:] == ["--record"]:
        manifest.write_text(json.dumps(identity(), indent=2)+"\n")
    print("text sweep", verified())
