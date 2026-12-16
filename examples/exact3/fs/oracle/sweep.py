"""Replay the copied K program against all committed cases with the pinned Pilot."""
import csv
import hashlib
import json
import os
import re
from pathlib import Path
import subprocess as sp
import sys
import tempfile

from audit import joined, helper_source

work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "fs-sweep"
pilot = work / "pilot"


def prepare():
    # Build unchanged upstream libraries outside both source trees.
    work.mkdir(parents=True, exist_ok=True)
    root = Path(os.environ["LASER"]).resolve().parent
    root = Path(sp.check_output(["git", "-C", root, "rev-parse", "--show-toplevel"], text=True).strip())
    pin = sp.check_output(["git", "-C", root, "rev-parse", "HEAD"], text=True).strip()
    assert pin == compiler_pin(), "Pilot checkout and running compiler differ"
    src = work / pin
    src.mkdir(exist_ok=True)
    archive = sp.check_output(["git", "-C", root, "archive", pin, "Cargo.toml", "Cargo.lock", "crates", "std"])
    sp.run(["tar", "-x", "-C", src], input=archive, check=True)
    build = work / "build"
    libs = ["laser-ir", "laser-pilot", "laser-syntax"]
    sp.run(["cargo", "build", "--release", "--offline", "--locked", "--target-dir", build,
            *[f"--package={lib}" for lib in libs]], cwd=src, check=True)
    out = build / "release"
    sp.run(["rustc", "-O", "--edition=2021", "oracle/pilot.rs", "-Ldependency="+str(out),
            *["--extern="+name+"="+str(out/("lib"+name+".rlib")) for name in
              [lib.replace("-", "_") for lib in libs]], "-o", pilot], check=True)
    print("Pilot", pin, flush=True)


def program_for(path):
    if path and path.parent.name=="windows":
        return windows_program(path)

    vectors = "".join(Path("oracle", f+".txt").read_text()
                      for f in ["vectors", "operations", "seeded", "private"])
    helpers = helper_source(path)
    program = joined()+"\n"+helpers.expandtabs(2)+"\n"+vectors.expandtabs(2)
    return program


def windows_program(path):
    tests = Path("oracle/windows", path.stem+".txt").read_text()
    return Path("windows/fields.lsrk").read_text()+"\n"+path.read_text().split("\n",1)[1]+"\n"+tests


def file_tests(program, path):
    # Keep tests that can reach a declaration from the mutated file, even
    # through trace helpers. The full Pilot command is the fallback.
    declarations = re.compile(r"(?m)^(?:pub )?(?:fn|const|record|sum) (\w+)")
    names = set(declarations.findall(path.read_text()))
    blocks = list(declarations.finditer(program))
    references = {}
    for i, match in enumerate(blocks):
        end = blocks[i+1].start() if i+1<len(blocks) else len(program)
        references[match[1]] = set(re.findall(r"\b\w+\b", program[match.end():end]))
    while True:
        callers = {name for name,refs in references.items() if not names.isdisjoint(refs)}
        if callers <= names:
            break
        names |= callers
    selected = sorted(n for n in names if n.startswith("test_efs_"))
    assert selected, path
    # When all tests exercise one module (the Windows clients), let the
    # fallback cover the second half of its cases.
    if path.parent.name=="windows":
        selected = selected[::2]
    selected = set(selected)
    cases = r"(?m)^pub fn (test_efs_\w+)\(\).*\n(?:[ \t].*\n)*"
    return re.sub(cases,lambda m: m[0] if m[1] in selected else "",program)


def test(path=None, fast=False):
    program = program_for(path)
    if fast:
        program = file_tests(program,path)
    result = sp.run([pilot], text=True, input=program, capture_output=True)
    if result.returncode:
        print(result.stderr, file=sys.stderr)
        if "EFS_LOG" in os.environ:
            reason = "failed-" if result.returncode == 1 and result.stderr.startswith("test_efs_") else "error-"
            with tempfile.NamedTemporaryFile(dir=os.environ["EFS_LOG"], prefix=reason, delete=False, mode="w") as log:
                log.write(result.stderr)
        sys.exit(1)
    assert int(result.stdout) == program.count("pub fn test_efs_")
    print("Pilot tests", result.stdout.strip())


def compiler_pin():
    return os.environ.get("LASER_PIN") or os.environ["K_PIN"]


def reusable(path, rows, saved):
    current = compiler_pin()
    return (saved.get("compiler_pin")==current
            and saved.get("sha256")==fingerprint(path,rows,current))


def fingerprint(path, rows, pin):
    # The sweep runs only these K tests in Pilot. Bind the outcomes to their
    # exact input (including helper tests) and to the seed and pilot driver.
    # Include every shared declaration used by this replay, the file's
    # regressions, its committed vectors and both command implementations.
    tests = program_for(path)
    drivers = {name:Path("oracle",name).read_text()
               for name in ("pilot.rs","sweep.py","audit.py")}
    if path.parent.name!="windows":
        drivers["order"] = Path("order").read_text()
    # kmutate may emit extra metadata. Hash the six fields archived below.
    rows = [{k: row[k] for k in ("file","line","was","became","result","source")} for row in rows]
    vendor = {str(f):hashlib.sha256(f.read_bytes()).hexdigest()
              for f in sorted(Path("vendor").rglob("*")) if f.is_file()}
    material = [path.read_text(), tests, drivers, 1, 40, rows, pin, vendor]
    return hashlib.sha256(json.dumps(material,sort_keys=True).encode()).hexdigest()


def read_rows():
    with Path("oracle/kmutate.tsv").open() as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def sweep():
    from collections import Counter
    prepare()
    test()
    old = read_rows()
    manifest = Path("oracle/sweep-pins.json")
    saved = json.loads(manifest.read_text())
    pins = {}
    retained = []
    current = compiler_pin()
    cases = []
    summary = {}
    cmd = 'python3 -B oracle/sweep.py'
    if os.environ.get("FS_ENV"):
        cmd = '. "$FS_ENV" && '+cmd
    paths = sorted(Path(".").glob("*.lsrk"))
    paths += sorted(p for p in Path("windows").glob("*.lsrk") if p.name!="fields.lsrk")
    for path in paths:
        name = str(path)
        rows = [r for r in old if r["file"]==name]
        if reusable(path, rows, saved.get(name,{})):
            retained.append(name)
            pins[name] = saved[name]
            cases.extend(rows)
            print("Retained", name, pins[name]["compiler_pin"])
            continue
        command = cmd+" "+name
        test(path)
        with tempfile.TemporaryDirectory(dir=work) as d:
            output = Path(d) / "faults.tsv"
            args = ["kmutate", str(path), "--root", ".", "--fast", command+" fast",
                    "--run", command, "--seed", "1",
                    "--max", "40", "--jobs", "2", "--out", output]
            run = sp.run(args, env=dict(os.environ, EFS_LOG=d))
            assert run.returncode in (0, 1)
            rows = list(csv.DictReader(output.open(), delimiter="\t", quoting=csv.QUOTE_NONE))
            assert len(rows) == 40
            counts = Counter(item["result"] for item in rows)
            assert set(counts) <= {"refused", "SURVIVED"}
            failures = [p.read_text() for p in Path(d).glob("error-*")]
            assert counts["refused"] == len(failures) + len(list(Path(d).glob("failed-*")))
            assert all("expected exclusive upper bound '..<'" in msg for msg in failures), failures
            assert len(failures) == sum("..<" in row["source"] and row["was"] == "<"
                                        for row in rows)
            for row in rows:
                if "..<" in row["source"] and row["was"] == "<":
                    assert row["result"] == "refused"
                    row["result"] = "invalid range syntax"
                row["file"] = name
                cases.append(row)
            pins[name] = dict(compiler_pin=current, sha256=fingerprint(path, rows, current))
    for name in pins:
        counts = Counter(r["result"] for r in cases if r["file"]==name)
        assert sum(counts.values())==40
        summary[name] = dict(seeded=sum(counts.values()), failed_tests=counts["refused"],
                             invalid=counts["invalid range syntax"], survived=counts["SURVIVED"],
                             compiler_pin=pins[name]["compiler_pin"], retained=name in retained)
    keys = ["file","line","was","became"]
    columns = keys + ["result", "source"]
    with Path("oracle/kmutate.tsv").open("w") as f:
        print(*columns, sep="\t", file=f)
        for row in cases:
            print(*(row[k] for k in columns), sep="\t", file=f)
    actual = Counter(tuple(row[k] for k in keys) for row in cases if row["result"] == "SURVIVED")
    with Path("mutation-survivors.tsv").open() as f:
        accepted = Counter(tuple(row[k] for k in keys)
                           for row in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE)
                           if row["reason"].strip())
    assert actual == accepted, (actual-accepted, accepted-actual)
    manifest.write_text(json.dumps(pins, indent=2)+"\n")
    (work/"summary.json").write_text(json.dumps(summary, indent=2)+"\n")


if __name__ == "__main__":
    if sys.argv[1:] == ["all"]:
        sweep()
    elif len(sys.argv) in (2,3) and sys.argv[1].endswith(".lsrk"):
        assert sys.argv[2:] in ([],["fast"])
        test(Path(sys.argv[1]),fast=bool(sys.argv[2:]))
    else:
        if sys.argv[1:] == ["prepare"]:
            prepare()
        test()
