"""Use the fixed Wasm cases first. Never compile Rust for an expansion fault."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

laser = os.environ["LASER"]
program = Path("template").read_text()
count = program.count("pub fn test_ct_expansion_")
assert count and count == Path("wasm_probe.lsrk").read_text().count("pub fn ct_expansion_")


def run(*args):
    return subprocess.run(args, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)


def native():
    Path("probe.lsrk").write_text(program)
    p = run(laser, "test", "probe.lsrk", "--json", "--native-timeout-ms", "360000")
    result = json.loads(p.stdout)
    assert result["test_report_version"] == 2
    entry, = result["entries"]
    assert entry["path"] == "probe.lsrk"
    if entry["status"] == "rejected" and result["entry_errors"] == 1:
        with open(os.environ["CT_MUTATION_ERRORS"], "a") as f:
            print("expansion", p.stdout[:350], file=f)
        assert p.returncode == 1
        return 1
    assert entry["status"] == "complete" and result["entry_errors"] == 0
    assert result["passed"] + result["failed"] == count
    assert set(result["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    assert result["ok"] == (result["failed"] == 0) == (p.returncode == 0)
    return p.returncode


def check():
    # A timed-out fast pass leaves no completion marker. Retry before
    # attempting the other arms, even when kmutate reuses the directory.
    digest = hashlib.sha256(Path("expansion.lsrk").read_bytes()).hexdigest()
    passed = Path("wasm-passed-" + digest)
    if not passed.is_file():
        build = run(laser, "build", "wasm_probe.lsrk", "--release", "--lean",
                    "--target=wasm32", "-o", "expansion.wasm")
        if build.returncode:
            # Classify a rejected entry separately from a failed test.
            assert native() != 0, build.stdout
            return 1
        p = run("node", "expansion.js", "expansion.wasm")
        if p.returncode:
            assert "expansion case " in p.stdout or "expansion trap " in p.stdout, p.stdout
            return 1
        assert int(p.stdout) == count
        passed.touch()
    return 0 if sys.argv[1:] == ["--fast"] else native()


try:
    result = check()
except Exception as exc:
    with open(os.environ["CT_MUTATION_ERRORS"], "a") as f:
        print("invalid", repr(exc), file=f)
    raise
sys.exit(result)
