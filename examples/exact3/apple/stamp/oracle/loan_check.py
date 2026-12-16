"""Compile a consumer with only the published K file available."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile


def check_loans(root, work, stage="all"):
    folder = work / "loans"
    folder.mkdir(exist_ok=True)
    source = root / "shared" if stage == "all" else Path(os.environ["KMUTATE_ROOT"])
    client = "loan_client.lsrk"
    shutil.copyfile(source / "stamp_loans.lsrk", folder / "stamp_loans.lsrk")
    shutil.copyfile(root / "oracle" / client, folder / client)
    names = sorted(re.findall(r'pub fn (test_ast_\w+)\(', (folder / client).read_text()))
    assert names and len(names) == len(set(names))
    result = dict(tests=names)

    def run(*args):
        p = subprocess.run(args, cwd=folder, text=True, stdout=subprocess.PIPE)
        if p.returncode:
            print(p.stdout[-3000:], file=sys.stderr)
            p.check_returncode()
        return p.stdout

    laser = os.environ["LASER"]
    if stage != "fast":
        report = json.loads(run(laser, "test", client, "--json", "--native-timeout-ms", "3600000"))
        assert report["test_report_version"] == 2 and report["ok"]
        assert not report["entry_errors"] and not report["failed"] and not report["fuel_exhausted"]
        entry, = report["entries"]
        assert (folder / entry["path"]).resolve() == (folder / client).resolve()
        assert entry["status"] == "complete" and not entry["error"]
        assert report["passed"] == len(names)
        assert sorted(t["name"] for t in entry["tests"]) == names
        assert all(t["status"] == "passed" for t in entry["tests"])
        assert set(report["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
        result.update(arms=report["arms"], passed=report["passed"])
    if stage == "test":
        return result
    build = [laser, "build", client, "--release", "--lean", "--json"]
    targets = {"wasm32": ["--target=wasm32", "-o", "loan.wasm"]}
    if stage == "all":
        targets["native64"] = ["--static-lib", "libloans.a", "--emit-abi", "."]
    for target, args in targets.items():
        info = json.loads(run(*build, *args))
        assert info["ok"] and info["verification_mode"] == "lean4"
        assert 0 < info["lean_approved"] <= info["lean_total"]
        result[target] = dict(approved=info["lean_approved"], total=info["lean_total"])
    run("node", root / "oracle/run.js", "loan.wasm", str(len(names)))
    result["wasm32"]["passed"] = len(names)
    return result


def compare_loans(root, work, deps, run):
    folder = work / "loans"
    run("rustc", "--edition=2021", "--crate-name", "loans", "--crate-type=rlib",
        "loan_client.rs", "-L", ".", "-lstatic=loans", "-o", "libloans.rlib", cwd=folder)
    run("rustc", "--edition=2021", "-O", "-Cstrip=debuginfo", *deps, "--extern",
        f"loans={folder}/libloans.rlib", root / "oracle/loan_reference.rs", "-o", folder / "compare")
    return json.loads(run(folder / "compare", capture=True))


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[1]
    if len(sys.argv) == 1:
        work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "ast_work"
        work.mkdir(parents=True, exist_ok=True)
        data = dict(compiler=os.environ["K_PIN"], shared=check_loans(root, work))
        (work / "shared.json").write_text(json.dumps(data, indent=2) + "\n")
        print(json.dumps(data))
    else:
        assert sys.argv[1:] in (["fast"], ["test"])
        with tempfile.TemporaryDirectory() as tmp:
            check_loans(root, Path(tmp), sys.argv[1])
