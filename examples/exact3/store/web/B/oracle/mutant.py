"""Small Wasm test join for kmutate copies, using the actual provider declarations."""
import os
from pathlib import Path
import subprocess as sp
import sys


def program(web):
    def read(name):
        return (web / (name + ".lsrk")).read_text()
    api = read("vendor/api/bytes")
    prefix = api[:api.index("fn sa_word")] + api[api.index("fn sa_compare"):api.index("// Only the store")]
    types = read("types")
    prefix += types[:types.index("record SwId")] + types[types.index("record SwRows"):types.index("record SwRun")]
    code = "\n".join(Path(f + ".lsrk").read_text() for f in ["rows", "order", "oracle/replay"])
    tests = "\n".join(Path(f + ".lsrk").read_text() for f in ["oracle/loans", "oracle/vectors"])
    return prefix + code.replace("@export_abi\n", "") + "\n" + tests


def compare(code, work, fast=False):
    path = work / "trial.lsrk"
    path.write_text(code)
    wasm = path.with_suffix(".wasm")
    sp.run([os.environ["LASER"], "build", path, "--dev" if fast else "--release", "--target=wasm32",
            "--wasm-ld-arg", "-zstack-size=1048576", "-o", wasm], check=True, stdout=sp.DEVNULL)
    p = sp.run(["node", "oracle/wasm.js", wasm], capture_output=True, text=True, timeout=10)
    if p.returncode:
        assert "laser_test_sw_" in p.stderr, p.stderr
        return False
    assert int(p.stdout) == code.count("pub fn test_sw_") > 0
    return True


if __name__ == "__main__":
    sys.exit(0 if compare(program(Path(os.environ["ROWS_WEB"])), Path.cwd(), fast="--fast" in sys.argv) else 1)
