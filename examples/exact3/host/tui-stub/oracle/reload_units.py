"""Additional K modules used by both the scratch package and the joined replay."""
import csv
import json
from laser_test import report
import os
from pathlib import Path
import shutil
import subprocess
import sys
import unit_samples

UNITS = {
    "facade": ["facade", "facade_vectors"],
    "retire": ["retire"],
    "boot": ["boot"],
    "dispatch": ["dispatch"],
    "retain": ["retain"],
    "failure": ["failure"],
    "snapshot": ["snapshot"],
}


def sources():
    return [Path(f"reload/{key}.lsrk") for key in UNITS]


def tests(key):
    return "".join(Path(f"oracle/{part}.lsrk").read_text() for part in UNITS[key])


def dependencies(key):
    return [Path("vendor/base/text.lsrk")] if key in ("retain", "failure") else []


def stage(tmp):
    shutil.copyfile("types.lsrk", tmp / "types.lsrk")
    for module in ("reload_hook", "timer_hooks", "generation_ring", "text", "artifact", "reload_diagnostic"):
        shutil.copyfile(f"shared/{module}.lsrk", tmp / f"{module}.lsrk")


def verify(tmp):
    import audit
    import facade
    from groups import combine
    tmp.mkdir(exist_ok=True)
    stage(tmp)
    laser = os.environ["LASER"]
    joined = tmp / "joined.lsrk"
    joined.write_text(combine([p.read_text() for p in [Path("vendor/base/text.lsrk"), *sources()]]))
    suite = tmp / "units.lsrk"
    suite.write_text(joined.read_text() + "\n".join(tests(key) for key in UNITS))
    build = json.loads(subprocess.check_output([laser, "build", joined, "--release", "--lean",
                        "--static-lib", tmp/"libjoined.a", "--emit-abi", tmp, "--json"]))
    assert build["ok"] and build["verification_mode"] == "lean4"
    r = report(subprocess.check_output([laser, "test", suite, "--json"]), suite)
    wasm = tmp / "units.wasm"
    subprocess.run([laser, "build", suite, "--release", "--lean", "--target=wasm32",
                    "-o", wasm], check=True)
    cases = int(subprocess.check_output(["node", "oracle/wasm.js", wasm]))
    assert cases == r["passed"]
    evidence = dict(sources=list(map(str,sources())), per_arm=cases, wasm=cases, arms=r["arms"],
                    approved=build["lean_approved"], residual=build["lean_total"]-build["lean_approved"])
    if "RUST_TREE" in os.environ:
        audit.instrument(tmp,"joined.rs")
        shutil.copyfile(Path(os.environ["RUST_TREE"])/"host/tui-stub/src/lib.rs", tmp/"lib.rs")
        evidence["interface"] = facade.install(tmp, tmp/"lib.rs")
    return evidence


def mutate(key):
    assert key in UNITS
    tmp = Path(os.environ["TMPDIR"]) / ("sample-" + key)
    tmp.mkdir(exist_ok=True)
    stage(tmp)
    file = f"{key}.lsrk"
    shutil.copyfile(Path("reload", file), tmp / file)
    (tmp / "tests").write_text(unit_samples.test_input(sys.modules[__name__], key))
    out = tmp / "mutations.tsv"
    out.unlink(missing_ok=True)
    cmd = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    cmd += unit_samples.command(key)
    job = subprocess.run(["kmutate", file, "--root", ".", "--run", cmd, "--out", out], cwd=tmp)
    assert job.returncode in (0,1)
    record(key, out)


def record(key, out):
    with open(out) as src:
        rows = list(csv.DictReader(src, delimiter="\t"))
    assert rows
    with open("reload/mutation-survivors.tsv") as src:
        allowed = {(r["line"], r["change"]) for r in csv.DictReader(src, delimiter="\t")
                   if r["file"] == key + ".lsrk" and r["reason"]}
    for row in rows:
        assert row["file"] == key + ".lsrk", row
        if row["result"] == "SURVIVED":
            allowed.remove((row["line"], row["was"] + " to " + row["became"]))
        else:
            assert row["result"] == "refused", row
    assert not allowed, allowed
    with Path("reload", key + "-mutations.tsv").open("w") as stream:
        writer = csv.DictWriter(stream, "file line class was became result".split(), delimiter="\t",
                                lineterminator="\n", extrasaction="ignore")
        writer.writeheader()
        writer.writerows(rows)
    unit_samples.record('reload', sys.modules[__name__], key)


if __name__ == "__main__":
    for key in sys.argv[1:] or UNITS:
        mutate(key)
