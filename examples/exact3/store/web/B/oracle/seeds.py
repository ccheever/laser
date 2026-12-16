"""One deliberately changed behavior per source variant."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess as sp
import tempfile

from mutant import compare, program


def seeded(d):
    source = program(Path(".."))
    refused = []
    with tempfile.TemporaryDirectory(dir=d) as tmp:
        with Path("oracle/mutations.tsv").open() as f:
            for suite, name, old, new in csv.reader(f, delimiter="\t"):
                pos = source.rindex(old) if name == "put_histogram" else source.index(old)
                assert pos < source.index("fn sw_test_key"), name
                variant = source[:pos] + new + source[pos+len(old):]
                if compare(variant, Path(tmp)):
                    raise AssertionError(f"surviving mutation {name}")
                refused.append(name)
    return refused


def sweep(d, files, force):
    source = [*files, *sorted(Path("oracle").glob("*.lsrk")), Path("oracle/mutant.py"), Path("oracle/wasm.js")]
    digest = hashlib.sha256(os.environ["K_PIN"].encode())
    for path in source:
        digest.update(hashlib.sha256(path.read_bytes()).digest())
    identity = digest.hexdigest()
    stored = Path("oracle/sweep.json")
    previous = json.loads(stored.read_text()) if stored.exists() else {}
    output = dict(sha256=identity, compiler_pin=os.environ["K_PIN"], results={})
    for name in ["rows", "order"]:
        path = Path(f"oracle/{name}.tsv")
        cached = previous.get("results", {}).get(name, {})
        command = ['kmutate', name+".lsrk", "--root", ".", "--run",
                   'if [ -n "$LANE_ROOT" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutant.py',
                   "--jobs", "2", "--timeout", "60", "--out", str(d / path.name)]
        if (force or previous.get("sha256") != identity or not path.exists()
                or cached.get("tsv") != hashlib.sha256(path.read_bytes()).hexdigest()):
            (d / path.name).unlink(missing_ok=True)
            p = sp.run(command, env=dict(os.environ, ROWS_WEB=str(Path("..").resolve())))
            assert p.returncode in (0, 1) and (d / path.name).is_file()
            path.write_bytes((d / path.name).read_bytes())
        with path.open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert rows and all(r["result"] == "refused" for r in rows), name
        output["results"][name] = dict(refused=len(rows), tsv=hashlib.sha256(path.read_bytes()).hexdigest())
    stored.write_text(json.dumps(output, indent=2) + "\n")
    return output


if __name__ == "__main__":
    print(seeded(Path(os.environ["TMPDIR"])))
