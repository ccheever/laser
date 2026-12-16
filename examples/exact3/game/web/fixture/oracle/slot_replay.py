"""Cheap registry replay, including in an isolated kmutate copy."""
import os
import subprocess
import tempfile
from pathlib import Path


def replay(work, registry, log, reject=False):
    driver = Path(os.environ.get("TINY_DRIVER", "../store/oracle/run.py"))
    src = work/"slots.lsrk"
    src.write_bytes(Path("oracle/slots.lsrk").read_bytes())
    (work/"registry.lsrk").write_text(registry)
    wasm = work/"slots.wasm"
    cmd = [os.environ["LASER"], "build", src, "--release", "--lean", "--target=wasm32", "-o", wasm]
    log.append(" ".join(map(str,cmd)).replace(str(work),"$WORK").replace(cmd[0],"$LASER"))
    subprocess.run(cmd, check=True, stdout=subprocess.PIPE)
    cmd = ["node", driver.with_name("replay.mjs"), wasm]
    log.append("node $DRIVER/replay.mjs $WORK/slots.wasm")
    r = subprocess.run(cmd, text=True, capture_output=True)
    if reject:
        assert r.returncode and "Error: laser_test_" in r.stderr, r.stderr
        return
    if r.returncode:
        raise RuntimeError(r.stderr)
    return int(r.stdout)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
        print(replay(Path(tmp), Path("registry.lsrk").read_text(), []))
