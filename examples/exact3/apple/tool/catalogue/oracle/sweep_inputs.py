"""Key each sweep by its actual staged K, replay driver and compiler inputs."""
import hashlib
import json
from pathlib import Path


def digest(data):
    return hashlib.sha256(data).hexdigest()


def command(unit):
    stem = Path(unit).stem
    if stem in ("cargo_rows", "metadata", "fresh", "audit_plan"):
        return stem.removeprefix("audit_") + "_once.py"
    return "focus.py " + unit


def drivers(unit):
    # The rendered K contains only the test bodies and provider declarations
    # actually used by the driver. Include the scripts that produce them too.
    entry = command(unit).split()[0]
    files = [Path("oracle") / entry, Path("oracle/sweep_inputs.py"),
             Path("../oracle/native_report.py"), Path("../oracle/projections.py"),
             Path("../oracle/compiler_guard.py"), Path("../oracle/environment.sh")]
    if entry == "focus.py":
        files.append(Path("oracle/check.py"))
        stem = Path(unit).stem
        tests = {"remote":"recipe", "arguments":"recipe", "machine":"machine",
                 "message":"lifecycle", "stream":"lifecycle", "audit_directives":"directive", "store_io":"io",
                 "normalized_path":"normalize", "dependency_path":"record",
                 "dependency_rule":"rule", "audit_environment":"audit"}.get(stem,stem.removeprefix("audit_"))
    else:
        tests = entry.removesuffix("_once.py")
    files.extend([Path("oracle") / (tests + "_tests.py"), Path("oracle/recipe_tests.py")])
    for path in (Path("oracle") / (tests + "_vectors.jsonl"), Path("oracle/vectors.jsonl")):
        if path.is_file() and (path.name!="vectors.jsonl" or tests in ("recipe","store","io","prune","lifecycle","machine")):
            files.append(path)
    return {str(p):digest(p.read_bytes()) for p in sorted(set(files))}


def signature(unit, staged, count):
    assert count > 0
    return dict(command=command(unit), scripts=drivers(unit),
                replay_sha256=digest(staged.encode()), replay_cases=count)


def explanations(unit):
    lines = Path("mutation-survivors.tsv").read_text().splitlines()
    rows = [s for s in lines[1:] if s.split("\t",1)[0]=="catalogue/"+unit]
    return digest(json.dumps([lines[0], *rows], separators=(",",":")).encode())


def validate(record):
    if record["seeded"] <= 0 or record["refused"] <= 0 or record["equivalent"] < 0:
        raise ValueError("missing refusal evidence")
    if record["seeded"] != record["refused"] + record["equivalent"]:
        raise ValueError("inconsistent sweep totals")
