"""One deliberately changed behavior per source variant."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess as sp
import tempfile

from mutant import compare, program


def identity(files):
    sources = [*files, *sorted(Path("oracle").glob("*.lsrk")),
               Path("oracle/mutant.py"), Path("oracle/wasm.js"), Path("oracle/seeds.py")]
    hashes = {str(f): hashlib.sha256(f.read_bytes()).hexdigest() for f in sources}
    digest = hashlib.sha256(os.environ["K_PIN"].encode())
    for value in hashes.values():
        digest.update(bytes.fromhex(value))
    return dict(sha256=digest.hexdigest(), compiler_pin=os.environ["K_PIN"], inputs=hashes)


def seeded(d, files):
    table = Path("oracle/mutations.tsv")
    report = identity([*files, table])
    with table.open() as f:
        faults = list(csv.reader(f, delimiter="\t"))
    names = [name for _, name, _, _ in faults]
    assert len(set(names)) == len(names) > 0
    stored = Path("oracle/directed.json")
    previous = json.loads(stored.read_text()) if stored.exists() else {}
    if previous == dict(report, refused=names):
        return previous
    source = program(Path(".."))
    implementation = source[:source.index("fn sw_test_key")]
    order = implementation.index("fn sw_rows_compare")
    refused = []
    counts = [0, 0]
    with tempfile.TemporaryDirectory(dir=d) as tmp:
        work = Path(tmp)
        assert compare(source, work, fast=True) and compare(source, work)
        for _, name, old, new in faults:
            start = order if name in {"put_histogram", "prior_histogram", "M4_emit"} else 0
            pos = implementation.index(old, start)
            counts[int(pos >= order)] += 1
            assert max(counts) <= 40
            variant = source[:pos] + new + source[pos+len(old):]
            if compare(variant, work, fast=True) and compare(variant, work):
                raise AssertionError(f"surviving mutation {name}")
            refused.append(name)
    report["refused"] = refused
    (d / "directed.json").write_text(json.dumps(report, indent=2) + "\n")
    return report


def sweep(d, files):
    report = identity(files)
    stored = Path("oracle/sweep.json")
    previous = json.loads(stored.read_text()) if stored.exists() else {}
    output = dict(report, results={})
    fields = ("file", "line", "was", "became", "source")
    with Path("mutation-survivors.tsv").open() as f:
        allowed = {tuple(r[k] for k in fields) for r in csv.DictReader(f, delimiter="\t") if r["reason"].strip()}
    for name in ["rows", "order"]:
        path = Path(f"oracle/{name}.tsv")
        cached = previous.get("results", {}).get(name, {})
        runner = ('if [ -n "$LANE_ROOT" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; '
                  'then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutant.py')
        command = ["kmutate", name+".lsrk", "--root", ".", "--fast", runner+" --fast",
                   "--run", runner, "--max", "40", "--jobs", "2", "--timeout", "60",
                   "--out", str(d / path.name)]
        if (any(previous.get(key) != value for key, value in report.items()) or not path.exists()
                or cached.get("tsv") != hashlib.sha256(path.read_bytes()).hexdigest()):
            (d / path.name).unlink(missing_ok=True)
            p = sp.run(command, env=dict(os.environ, ROWS_WEB=str(Path("..").resolve())))
            assert p.returncode in (0, 1) and (d / path.name).is_file()
            path = d / path.name
        with path.open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert len(rows) == 40 and all(r["result"] in {"refused", "SURVIVED"} for r in rows), name
        survivors = [tuple(r[k] for k in fields) for r in rows if r["result"] == "SURVIVED"]
        for mutant in survivors:
            assert mutant in allowed, mutant
            allowed.remove(mutant)
        output["results"][name] = dict(refused=len(rows)-len(survivors), equivalent=len(survivors),
                                       tsv=hashlib.sha256(path.read_bytes()).hexdigest())
    (d / "sweep.json").write_text(json.dumps(output, indent=2) + "\n")
    return output
