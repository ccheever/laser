"""Build the guide's examples in a fresh directory per input."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import sys

HERE = Path(__file__).resolve().parent
LASER = os.environ.get("LASER", "laser")


def run(*args, cwd, capture=False):
    print("+", *args, flush=True)
    return subprocess.run(args, cwd=cwd, check=True, text=True,
                          stdout=subprocess.PIPE if capture else None).stdout


def build(name, out):
    src = HERE / name
    entry = src / "app.lsrk"
    native = [LASER, "build", entry, "--release", "--lean", "--emit-abi", out,
              "--static-lib", out / "libapp.a"]
    if name == "owner":
        run(*native, "--owner", "Store", cwd=out)
        shutil.copyfile(src / "client.rs", out / "client.rs")
        run("rustc", "--edition=2024", "client.rs", "-Lnative=.", "-lstatic=app", cwd=out)
        run(out / "client", cwd=out)
        return

    run(*native, "--target=native64", cwd=out)
    run(LASER, "build", entry, "--release", "--lean", "--target=wasm32",
        "-o", out / "a.wasm", cwd=out)
    if name == "rows":
        run("clang", "-I", out, src / "driver.c", "libapp.a", "-o", "driver", cwd=out)
        run(out / "driver", cwd=out)
        run("node", src / "driver.cjs", cwd=out)
        return

    result = json.loads(run(LASER, "test", entry, "--json", cwd=out, capture=True))
    entries = result["entries"]
    if (result["test_report_version"] != 2 or result["entry_errors"] or
            len(entries) != 1 or entries[0]["path"] != str(entry) or
            entries[0]["status"] != "complete" or
            len(entries[0]["tests"]) != result["passed"] or
            any(t["status"] != "passed" for t in entries[0]["tests"]) or
            not result["ok"] or result["failed"] or not result["passed"] or
            set(result["arms"]) != {"native-o3", "native-asan-ubsan", "pilot"}):
        raise RuntimeError(result)
    run("node", HERE / "tests.cjs", str(result["passed"]), cwd=out)
    if name == "choice":
        run("rustc", "--edition=2024", src / "check.rs", "-C", "link-arg=libapp.a",
            "-o", "compare", cwd=out)
        run(out / "compare", cwd=out)
    if name in ("sorted", "table"):
        probe = out / "probe"
        probe.mkdir()
        lib = probe / "libprobe.a"
        run(LASER, "build", HERE / "adapter/probe.lsrk", "--target=native64",
            "--release", "--lean", "--emit-abi", probe, "--static-lib", lib, cwd=out)
        run("node", HERE / "adapter/lookup.cjs", cwd=out)
        run(sys.executable, HERE / "adapter/check.py", out / "libapp.a", lib, cwd=out)


if __name__ == "__main__":
    for example in ("local", "width", "sorted", "table", "choice", "nested", "edits", "rows",
                    "arena", "pred", "visitor", "owner"):
        with tempfile.TemporaryDirectory(prefix=example + "-") as tmp:
            build(example, Path(tmp))
        print("PASS", example, flush=True)
