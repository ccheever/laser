"""Audit the sample and bind each result to the tested input files."""
import csv
import hashlib
import json
import os
from pathlib import Path
from sources import SURFACE, focused, implementation, read


def report(names, dest):
    folder = Path("surface")
    with (folder / "mutation-survivors.tsv").open() as f:
        allowed = {(r["file"], r["line"], r["change"]) for r in csv.DictReader(f, delimiter="\t")
                   if r["reason"]}
    result = {}
    failures = []
    for key in names:
        source = implementation(key)
        root = dest / key
        before, after = focused(key, read(folder / "oracle/vectors.txt"))
        assert read(root / "prior.txt") == before
        assert read(root / "expected.txt") == after
        assert read(root / source.name) == read(source)
        assert read(root / "types.lsrk") == read("types.lsrk")
        h = hashlib.sha256(os.environ["K_PIN"].encode())
        for part in (read("types.lsrk"), before, read(source), after):
            h.update(part.encode())
        with (dest / (key+".tsv")).open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert rows
        for row in rows:
            assert row["file"] == source.name
            change = row["was"] + " to " + row["became"]
            item = row["file"], row["line"], change
            if row["result"] != "refused" and (row["result"] != "SURVIVED" or item not in allowed):
                failures.append(item)
        result[key] = dict(input_sha256=h.hexdigest(), sampled=len(rows),
                           refused=sum(row["result"] == "refused" for row in rows))
    if failures:
        raise SystemExit(f"Unresolved mutations {failures}")
    print(result)
    if set(names) == set(SURFACE):
        record = dict(compiler=os.environ["K_PIN"], command="./check.sh mutate", modules=result)
        (folder / "mutations.json").write_text(json.dumps(record, indent=2)+"\n")
