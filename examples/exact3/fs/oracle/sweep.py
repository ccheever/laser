"""Replay the copied K program against all committed cases with the pinned Pilot."""
import os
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


def test():
    vectors = "".join(Path("oracle", f+".txt").read_text()
                      for f in ["vectors", "operations", "seeded", "private"])
    helpers = helper_source()
    program = joined()+"\n"+helpers.expandtabs(2)+"\n"+vectors.expandtabs(2)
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


def sweep():
    import csv
    import json
    from collections import Counter
    prepare()
    test()
    cases = []
    summary = {}
    cmd = 'python3 -B oracle/sweep.py'
    if os.environ.get("FS_ENV"):
        cmd = '. "$FS_ENV" && '+cmd
    for path in sorted(Path(".").glob("*.lsrk")):
        with tempfile.TemporaryDirectory(dir=work) as d:
            output = Path(d) / "faults.tsv"
            args = ["kmutate", str(path), "--root", ".", "--run", cmd, "--seed", "1",
                    "--max", "40", "--jobs", "3", "--out", output]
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
                cases.append(row)
            summary[str(path)] = dict(seeded=len(rows), failed_tests=counts["refused"]-len(failures),
                                      invalid=len(failures), survived=counts["SURVIVED"])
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
    (work/"summary.json").write_text(json.dumps(summary, indent=2)+"\n")


if __name__ == "__main__":
    if sys.argv[1:] == ["all"]:
        sweep()
    else:
        if sys.argv[1:] == ["prepare"]:
            prepare()
        test()
