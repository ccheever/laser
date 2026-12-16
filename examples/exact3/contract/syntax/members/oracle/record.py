"""Bind historical seed-41 results to the complete compilation and replay."""
import hashlib
import json
import os
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[1]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs():
    vendor = root.parent / "vendor/base"
    paths = {
        "joined": Path("joined.lsrk"),
        "shared_and_lex": Path("syntax.lsrk"),
        "tests": root / "tests.lsrk",
        "replay": Path("replay.lsrk"),
        "vectors": root / "oracle/vectors.tsv.gz",
    }
    for file in ("audit.py", "sweep.sh", "replay.py", "replay.lsrk", "record.py"):
        paths[file] = root / "oracle" / file
    for path in sorted(vendor.rglob("*")):
        if path.is_file():
            paths["vendor/" + str(path.relative_to(vendor))] = path
    return dict(compiler=os.environ["K_PIN"], **{k: digest(v) for k, v in paths.items()})


def signature(name, lines, context):
    key = dict(context, source=digest(root / (name + ".lsrk")))
    return dict(inputs=hashlib.sha256(json.dumps(key, sort_keys=True).encode()).hexdigest(),
                results=hashlib.sha256("".join(lines).encode()).hexdigest())


def records(name, path):
    header, *rows = Path(path).read_text().splitlines(keepends=True)
    return [header] + [r for r in rows if r.startswith(name + ".lsrk\t")]


def manifest():
    context = inputs()
    result = {}
    for module in (root / "sources.txt").read_text().splitlines():
        name = Path(module).stem
        rows = records(name, "mutations.tsv")
        assert len(rows) > 1
        result[name] = signature(name, rows, context)
    Path("sweep.json").write_text(json.dumps(dict(context=context, files=result), indent=2) + "\n")


def reuse(name):
    path = root / "oracle/sweep.json"
    if not path.exists():
        return False
    data = json.loads(path.read_text())
    context = inputs()
    if data.get("context") != context:
        return False
    lines = records(name, root / "oracle/mutations.tsv")
    if signature(name, lines, context) != data["files"].get(name):
        return False
    Path(name + ".tsv").write_text("".join(lines))
    Path(name + ".retained").write_text(context["compiler"] + "\n")
    print(f"{name}: retained {len(lines)-1} edits under {context['compiler']}")
    return True


if __name__ == "__main__":
    sys.exit(0 if reuse(sys.argv[1]) else 1)
