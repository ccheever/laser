"""Run each seeded K fault (oracle/mutations.py) through the runtime audit
and the unchanged Rust suites on the K overlay, not only the K tests.

Each fault is seeded into the joined production K. The audit's adapted
caller is rebuilt on that library and compared with the unchanged stock
caller; then both suites run on the overlay. A stage that fails ends the
fault's run. A fault counts as refused by a stage when that stage passes
on the unchanged library and fails on the fault.
"""
import json
import os
import re
import shutil
import subprocess
from pathlib import Path
import audit
import mutations
import workspace as ws
from integrate import overlay


def seeded(prod, src, out, build, run, library):
    functions = {m[1]: m[0] for m in re.finditer(r"^(?:@export_abi\n)?(?:pub )?fn (\w+)\(.*\n(?:\t.*\n|\n)*", prod, re.M)}
    ws.OUT = out
    work = overlay(out)
    host = next(l.split()[1] for l in subprocess.check_output(["rustc", "-vV"], text=True).splitlines()
                if l.startswith("host:"))
    tmp = out / "audit"
    tmp.mkdir(exist_ok=True)

    def stages(text, label):
        src.write_text(text)
        bindings = library(src, out, build, run, out)
        labels, guarded = audit.compile_callers(out, tmp, kinds=("stock", "adapted") if label == "base" else ("adapted",))
        try:
            audit.exercise(tmp, labels, guarded)
        except (AssertionError, subprocess.CalledProcessError, subprocess.TimeoutExpired) as e:
            return "audit", str(e).splitlines()[0][:300] if str(e) else type(e).__name__
        # The suites link the rebuilt library at the same path; the touched
        # crate root makes Cargo rebuild exact-layout and its dependents.
        (work / "layout/api/src/lib.rs").touch()
        env = {"CARGO_TARGET_" + host.upper().replace("-", "_") + "_RUSTFLAGS": bindings, "RUSTDOCFLAGS": bindings}
        for package in ("exact-layout", "exact-layout-flex"):
            try:
                ws.suite(work, package, "--", "--include-ignored",
                         *(["--skip", "edge_shares_are_the_measured_sizes_on_wasm32"] if package == "exact-layout-flex" else []),
                         env=env, label=f"{package}-{label}")
            except subprocess.CalledProcessError:
                log = (out / f"{work.name}-{package}-{label}.log").read_text()
                failed = re.findall(r"^test (\S+) \.\.\. FAILED$", log, re.M)
                return package, (", ".join(failed[:5]) or log.strip().splitlines()[-1])[:300]
        return None, None

    stage, why = stages(prod, "base")
    assert stage is None, ("the unchanged library fails", stage, why)
    results = []
    # SCENE_SEEDS=a:b runs a slice and a,b,c a list, so runners can share the seeds.
    chosen = os.environ.get("SCENE_SEEDS") or ":"
    if ":" in chosen:
        first, last = (int(x) if x else None for x in chosen.split(":"))
        chosen = range(len(mutations.SEEDS))[first:last]
    else:
        chosen = [int(x) for x in chosen.split(",")]
    for i in chosen:
        test, fn, before, after = mutations.SEEDS[i]
        target = "la_" + fn
        body = functions[target]
        assert body.count(before) == 1, (target, before)
        text = prod.replace(body, body.replace(before, after), 1)
        stage, why = stages(text, f"seed{i}")
        results.append(dict(seed=i, function=target, was=before, became=after, refused_by=stage, failure=why))
        print("seed", i, target, stage or "ACCEPTED", why or "", flush=True)
    src.write_text(prod)
    report = dict(seeds=len(results), range=os.environ.get("SCENE_SEEDS", ""), refused_by_audit=sum(r["refused_by"] == "audit" for r in results),
                  refused_by_suites=sum(r["refused_by"] in ("exact-layout", "exact-layout-flex") for r in results),
                  accepted=[r for r in results if r["refused_by"] is None], results=results)
    (out / "seeded-faults.json").write_text(json.dumps(report, indent=1) + "\n")
    print("Seeded faults", len(results), "audit refused", report["refused_by_audit"],
          "suites refused", report["refused_by_suites"], "accepted", len(report["accepted"]), flush=True)
    return report
