"""Replay committed stock vectors in this checkout, including a kmutate copy."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

def suite(fast=False):
    files = Path("modules").read_text().split() + ["oracle/registration.lsrk", "oracle/replay.lsrk", "oracle/registration_replay.lsrk"]
    if fast:
        files = Path("modules").read_text().split() + ["oracle/replay.lsrk"]
    source = "\n".join(Path(f).read_text() for f in files)
    groups = []
    for line in Path("oracle/vectors.txt").read_text().splitlines():
        name, count, raw = line.split()
        if fast and name != "gsc_trace":
            continue
        assert name not in groups and int(count) > 0
        groups.append(name)
        data = "".join(f"\\x{b:02x}" for b in bytes.fromhex(raw))
        source += f'\n@export_abi\npub fn test_{name}() -> bool:\n\treturn replay_{name}(b"{data}")\n'
    assert groups
    return source, len(groups)

if __name__ == "__main__":
    fast = sys.argv[1:] == ["--fast"]
    source, n = suite(fast)
    scratch = Path(os.environ["CARGO_TARGET_DIR"]).resolve().parent
    with tempfile.TemporaryDirectory(dir=scratch) as out:
        Path(out, "replay.lsrk").write_text(source)
        if fast:
            subprocess.run([os.environ["LASER"], "build", "replay.lsrk", "--target=wasm32",
                            "--dev", "-o", "suite.wasm"], cwd=out, check=True,
                           env=dict(os.environ, TMPDIR=out))
            raise SystemExit(subprocess.run(["node", Path("oracle/wasm.mjs").resolve(),
                                             "laser_test_gsc_trace"], cwd=out).returncode)
        result = subprocess.run([os.environ["LASER"], "test", "replay.lsrk"], cwd=out,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                                env=dict(os.environ, TMPDIR=out))
        print(result.stdout)
        raise SystemExit(result.returncode or int(f"{n}/{n} passed" not in result.stdout))
