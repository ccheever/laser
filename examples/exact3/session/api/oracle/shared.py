"""Join the published API and complete declarations from pinned peers."""
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import tempfile
import subprocess
from replay import joined, test_command, checked_report, fast_run


def declarations(line):
    name, *keep = line.split()
    src = re.sub(r"(?m)^from .*\n", "", Path(name).read_text())
    if not keep:
        return src + "\n"
    # Selected peer functions are internal K calls, with no C export.
    src = re.sub(r"(?m)^@export_abi\n", "", src)
    parts = re.split(r"(?m)(?=^(?:pub )?(?:fn|const|record) )", src)
    units = {m[1]: part for part in parts
             if (m := re.match(r"(?:pub )?(?:fn|const|record) (\w+)", part))}
    return "".join(units[k] + "\n" for k in keep)


def bundle():
    return joined() + "".join(map(declarations, Path("shared/order").read_text().splitlines()))


def cases():
    vectors = Path("oracle/vectors.lsrk").read_text().split("\n\n")
    replay = [v.replace("sa_wire(", "sa_shared_wire(") for v in vectors
              if re.search(r"sa_wire\(kind: (10|11|33|35|36|37|38|40|41),", v)]
    assert len(replay) == 75
    return "\n\n".join(replay)+"\n"+ "".join(f.read_text()+"\n" for f in sorted(Path("shared/tests").glob("*.lsrk")))


def wasm_source(raw):
    # Wasm cannot export a function taking a K arena. Keep the three
    # state transitions inside their public test callers, bodies intact.
    result, count = re.subn(r"(?m)^pub (?=fn .*Arena\[)", "", raw)
    assert count == 3
    return result


def shared_checks(laser, work, run):
    raw = bundle()
    tests = cases()
    src = work/"shared.lsrk"
    src.write_text(raw)
    proof = json.loads(run(laser, "verify", src, "--lean", "--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    approved = proof["lean_approved_sites"]
    test = work/"shared-tests.lsrk"
    test.write_text(raw+tests)
    verdict = checked_report(test, run(*test_command(laser, test)), tests.count("pub fn test_"))
    source = work/"shared-wasm.lsrk"
    source.write_text(wasm_source(raw)+tests)
    wasm = work/"shared.wasm"
    run(laser, "build", source, "--target=wasm32", "--wasm-ld-arg=-zstack-size=4194304",
        "--lean", "--release", "-o", wasm)
    count = int(run("node", "oracle/wasm.js", wasm).split()[-1])
    assert count == verdict["passed"]
    return dict(approved=approved, residual=proof["lean_total_sites"]-approved,
                source_sha256=hashlib.sha256(raw.encode()).hexdigest(),
                tests_sha256=hashlib.sha256(tests.encode()).hexdigest(),
                arms=verdict["arms"], passed=count, wasm32=count, wire_vectors=75)


def sample(pin, logs=()):
    from sweeps import digest
    table = Path("oracle/review1217.tsv")
    manifest = Path("oracle/shared.json")
    if logs:
        rows = []
        for path in map(Path, logs):
            data = path.read_text().splitlines()
            assert len(data) == 7
            if not rows:
                rows.append(data[0])
            assert data[0] == rows[0]
            rows.extend(data[1:])
        table.write_text("\n".join(rows)+"\n")
    files = sorted(Path("shared").glob("*.lsrk"))
    rows = [r.split("\t") for r in table.read_text().splitlines()[1:]]
    assert len(rows) == 6*len(files) == 24
    for f in files:
        source = f.read_text().splitlines()
        selected = [r for r in rows if r[0] == str(f)]
        assert len(selected) == 6 and any(r[5] == "refused" for r in selected)
        for r in selected:
            assert r[5] in ("refused", "SURVIVED") and source[int(r[1])-1].strip() == r[7].strip()
            if r[5] == "SURVIVED":
                assert any(line.startswith("\t".join(r[:2])+"\t")
                           for line in Path("mutation-survivors.tsv").read_text().splitlines())
    sources = [Path("order"), Path("shared/order"), Path("oracle/vectors.lsrk"),
               Path("oracle/shared.py"), Path("oracle/replay.py"), table, *files,
               *sorted(Path("shared/tests").glob("*.lsrk"))]
    data = dict(compiler_pin=pin, seed=1217, maximum=6, jobs=2,
                fast="python3 -B oracle/shared.py fast FILE.lsrk",
                run="python3 -B oracle/shared.py replay FILE.lsrk",
                joined_sha256=hashlib.sha256(bundle().encode()).hexdigest(),
                sha256={str(p): digest(p) for p in sources})
    if logs:
        manifest.write_text(json.dumps(data, indent=2)+"\n")
    assert json.loads(manifest.read_text()) == data
    return dict(sampled=len(rows), refused=sum(r[5]=="refused" for r in rows),
                manifest_sha256=digest(manifest))


if __name__ == "__main__":
    if sys.argv[1] == "emit":
        print(bundle(), end="")
    elif sys.argv[1] == "sample":
        print(sample(os.environ.get("K_PIN") or os.environ["LASER_PIN"], sys.argv[2:]))
    elif sys.argv[1] == "join":
        print(bundle() + cases())
    elif sys.argv[1] in ("fast", "replay"):
        module = sys.argv[2]
        if module == "shared/requested.lsrk":
            raw = "".join(map(declarations, ["vendor/studio/board.lsrk",
                          "vendor/session/archive/schema.lsrk", module]))
            tests = Path("shared/tests/requested.lsrk").read_text()
        else:
            raw, tests = bundle(), cases()
        with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as work:
            source = Path(work)/"cases.lsrk"
            if sys.argv[1] == "fast":
                failure = fast_run(source, raw, tests, module)
                if failure:
                    sys.exit(failure)
            else:
                source.write_text(raw+tests)
                output = subprocess.check_output(test_command(os.environ["LASER"],source),text=True)
                checked_report(source,output,tests.count("pub fn test_"))
