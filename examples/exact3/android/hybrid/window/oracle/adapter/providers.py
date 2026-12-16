"""Compose the same providers used by the Android lead, in scratch only."""
from pathlib import Path
import os
import runpy
import subprocess
import sys
import json

def install(pkg, oracle):
    root = oracle.parents[1]
    work = Path(os.environ["TMPDIR"]).resolve()
    tree = pkg.parents[1]
    # In a parent run, the other groups have already been composed.
    if work.name == "window":
        import combined
        import navigation
        import check
        inputs = combined.joined(work, ["navigation", "session", "window"])
        check.run([check.LASER, "build", "hybrid.lsrk", "--release", "--lean",
                   "--static-lib", "libfields.a", "--emit-abi", "abi"])
        navigation.install(root, pkg)
        runpy.run_path(str(root/"session/oracle/setup.py"))["install"](pkg, root/"session/oracle")
        (work/"joined.json").write_text(json.dumps(inputs))
    subprocess.run([sys.executable, root/"shared/oracle/app_provider.py",
                    work/"app-provider", tree], check=True)
    if work.name == "window":
        plan = work/"plan-provider"
        plan.mkdir(exist_ok=True)
        subprocess.run([sys.executable, oracle/"adapter/plan.py", tree], cwd=plan, check=True)

def evidence(work):
    import re
    text=(work/"integrated.log").read_text()
    binary,=re.findall(r"Running unittests src/lib.rs \((.+)\)",text)
    cmd=[binary,"window::","--nocapture","--test-threads=1"]
    run=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,check=True)
    (work/"providers.log").write_text(run.stdout)
    returned=sorted(set(re.findall(r"CE_RETURN\[(\w+)\]",run.stdout)))
    required={"ce_exact_app_new","ce_exact_app_auth_epoch","ce_exact_app_register_window",
              "ce_exact_app_unregister_window","ce_exact_app_find_window_by_target",
              "ce_set_fold_geometry","ce_column_rects","ce_export_nav_snapshot"}
    assert required<=set(returned), required-set(returned)
    assert "K plan decode returned" in run.stdout
    return dict(registry=json.loads((work/"app-provider/provider.json").read_text()),
                plan=json.loads((work/"plan-provider/provider.json").read_text()),
                inputs=json.loads((work/"joined.json").read_text()),
                commands=["python3 shared/oracle/app_provider.py $WORK/app-provider $TREE",
                          "python3 window/oracle/adapter/plan.py $TREE",
                          "exact_android window:: --nocapture --test-threads=1"],
                observed=returned, plan_decode=True,
                window_tests=int(re.search(r"test result: ok. (\d+) passed",run.stdout)[1]))
