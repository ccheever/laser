"""Use the clock-limit test's original component and delta sequence."""
from pathlib import Path
import json
import re
import shutil


def fixtures(rust, work):
    src = rust / "engine/core-plan"
    clock = (src / "tests/state.rs").read_text().split("fn the_clock_limit_holds_with_and_without_state()",1)[1]
    declared, = re.findall(r'("component App(?:\\.|[^"\\])*")', clock)
    (work / "state.contract").write_text(json.loads(declared))
    deltas = re.findall(r"s\.advance\(([^)]+)\)", clock)
    assert deltas and "MAX - 1." in clock and "/apps/hello/app.contract" in clock
    (work / "deltas.rs").write_text("[" + ",".join(deltas) + "]")
    routes = (src / "tests/routes.rs").read_text()
    route = re.search(r'contract::compile\(("routes nav(?:\\.|[^"\\])*")\)', routes)
    (work / "route.contract").write_text(json.loads(route[1]))
    shutil.copy("oracle/harvest.rs", work)
    shutil.copy("oracle/queues.rs", work)
    shutil.copy("oracle/turns.rs", work)


def harvest(run, rust, work):
    fixtures(rust, work)
    log = run(2, "cargo", "build", "--locked", "--offline", "--message-format=json",
              "-p", "exact-core-link", "-p", "contract", cwd=rust)
    files = [Path(f) for line in log.splitlines() if line.startswith("{")
             for f in json.loads(line).get("filenames", []) if f.endswith((".rlib", ".so", ".dylib"))]
    flags = []
    for name in ["contract", "exact_plan", "exact_core", "exact_core_plan", "exact_core_link"]:
        matches = [p for p in files if re.fullmatch("lib" + name + "(-[a-f0-9]+)?.rlib", p.name)]
        if len(matches) != 1:
            raise ValueError(f"{name} produced {matches}")
        flags.extend(["--extern", f"{name}={matches[0]}"])
    run(2, "rustc", "--edition=2024", *flags, *sorted({f"-Ldependency={p.parent}" for p in files}),
        work / "harvest.rs", "-o", work / "harvest", cwd=rust)
    return run(2, "./harvest")
