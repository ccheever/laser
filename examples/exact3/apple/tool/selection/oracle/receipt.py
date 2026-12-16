"""Tie each selection claim to checked outputs of this run."""
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import subprocess
import sys

root = Path(__file__).resolve().parents[2]
sys.path.append(str(root/"oracle"))
import compiler_guard
import native_report


def digest(source):
    return sha256(source.read_bytes()).hexdigest()


def providers():
    snapshots = Path(os.environ.get("AT_BASE_SNAPSHOTS", root.parents[1]/"base/snapshot"))
    releases = sorted(p for p in snapshots.iterdir() if p.is_dir() and p.name.isdigit())
    checked = {}
    for p in Path("order").read_text().splitlines():
        if "/vendor/base/" not in p:
            continue
        name = p.split("/vendor/base/")[-1]
        matches = [d.name for d in releases if (d/name).is_file()
                   and (d/name).read_bytes() == Path(p).read_bytes()]
        if not matches:
            raise ValueError(f"{p} is not a published base file")
        print(p, "matches", matches[-1], flush=True)
        checked[p] = matches[-1]
    if not checked:
        raise RuntimeError("missing base inputs")
    return checked


def finish(folder, identity, invocation, native, wasm, command, generated, seeds, survey, loans,
           integrated, full=None):
    import replay
    program = replay.source()
    data = replay.rows()
    expected = replay.tests(data)
    for file, text in [("selection.lsrk", program),
                       ("selection_test.lsrk", program + "\n" + expected),
                       ("selection_wasm.lsrk", program + "\n" + expected.replace(
                           "pub fn test_", "@export_abi\npub fn test_"))]:
        if (folder/file).read_text() != text:
            raise RuntimeError(file + " changed since it ran")
    report = json.loads((folder/"native.log").read_text())
    count = native_report.validate(report, 0, "selection_test.lsrk", len(data)+6)
    if digest(folder/"actual.jsonl") != digest(Path("oracle/vectors.jsonl")):
        raise RuntimeError("Rust reference changed")
    if integrated["archive_sha256"] != digest(folder/"libselection.a"):
        raise RuntimeError("different integration archive")
    if not integrated["adapter"]["bypasses_refused"] or integrated["claimed"]:
        raise RuntimeError("invalid adapter evidence")
    if digest(folder/"libat.a") != integrated["archive_sha256"]:
        raise RuntimeError("linked library differs from measured archive")
    for field, value in identity.items():
        if integrated[field] != value:
            raise RuntimeError("integration changed " + field)
    names = [p for p in Path("order").read_text().splitlines() if not p.startswith("../")]
    if set(survey) != set(names):
        raise RuntimeError("missing mutation results")
    missed = [name for name, row in survey.items() if row["result"] != "refused"]
    if missed:
        raise RuntimeError("inspect surviving mutations in " + str(missed))
    hashes = {p:digest(Path(p)) for p in Path("order").read_text().splitlines()}
    hashes["../types.lsrk"] = digest(Path("../types.lsrk"))
    for name in ["order", "check.sh", "coverage.csv", "mutation-survivors.tsv"]:
        hashes[name] = digest(Path(name))
    for path in sorted(Path("oracle").rglob("*")):
        if path.suffix in (".rs", ".py", ".jsonl"):
            hashes[str(path)] = digest(path)
    previous = {}
    for record, path in [("../tier2.json", "apple/tool/src/tier2_selection_tests.rs"),
                         ("../archives.json", "apple/tool/src/selection_tests.rs"),
                         ("../clock-archive.json", "apple/tool/tests/clock_selection.rs")]:
        body = json.loads(Path(record).read_text())
        reported = body.get("reference", body)["source_sha256"]
        if reported != integrated["tests"][path]["sha256"]:
            raise RuntimeError(record + " is from a different test source")
        previous[record] = dict(test=path, sha256=digest(Path(record)))
    evidence = dict(exact3_pin=os.environ["EXACT3_PIN"], **identity,
        rustc=subprocess.check_output(["rustc","--version"], text=True).strip(),
        host=platform.platform(), invocation=invocation, source_sha256=hashes, base=providers(),
        rung1=dict(library=native, wasm_tests=wasm),
        history="oracle/previous.json", prior_host_checks=previous,
        rung2=dict(commands=[command, "cmp actual.jsonl oracle/vectors.jsonl",
            native_report.command("selection_test.lsrk"),
            "node ../oracle/wasm.js selection.wasm " + str(count),
            "python3 -B oracle/query_seeds.py", "python3 -B oracle/survey.py"],
            vectors=len(data), private_checks=count-len(data), native=count, arms=report["arms"],
            wasm=count, generated=generated, query_seeds=seeds, loans=loans,
            survey=dict(command="kmutate FILE --root . --jobs 1 --max 1 --seed 1 --out result.tsv --run 'python3 -B $SELECTION_SURVEY FILE'",
                        files=len(survey), refused=len(survey)-len(missed), results=survey),
            exhaustive=full), rung3=integrated)
    compiler_guard.verify(identity)
    Path("evidence.json").write_text(json.dumps(evidence, indent=2)+"\n")
    if integrated["differences"]:
        raise RuntimeError(integrated["differences"])
