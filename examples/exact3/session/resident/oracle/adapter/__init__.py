import os
import re
import runpy
from pathlib import Path

from .install import install


def suite(tree, dest, run, report, stock):
    if not stock:
        report["entries"] = install(tree, dest)
        # Recreating the scratch tree can leave a build script for the previous archive.
        run("cargo", "clean", "--offline", "--locked", "-p", "resident_k", cwd=tree)
    report["browser"] = runpy.run_path("../checks/oracle/adapter/browser.py")["browser"](tree)
    run("cargo", "build", "--offline", "--locked", "-p", "exact-cli", "--bins", cwd=tree)
    os.environ["EXACT_SESSION_TEST_PREBUILT"] = "1"
    counts = runpy.run_path("../checks/oracle/counts.py")["totals"]
    for package in ("exact-session", "exact-session-host-engine"):
        result = run("cargo", "test", "--offline", "--locked", "--no-fail-fast",
                     "-p", package, "--", "--test-threads=1", cwd=tree, check=False)
        output = result.stdout + "\n" + result.stderr
        (dest / (("control-" if stock else "adapted-")+package+".log")).write_text(output)
        totals = counts(result.stdout)
        totals["exit"] = result.returncode
        print(package, totals, flush=True)
        if result.returncode:
            failures = re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*", result.stdout, re.S)
            text = "\n".join(failures) or output[-4000:]
            totals["output"] = text.replace(str(tree), "$TREE").replace(str(dest.parent), "$TARGET")
        report[package] = totals
        if not totals["passed"]:
            print(output[-2500:], flush=True)
            raise RuntimeError("No tests ran for "+package)
