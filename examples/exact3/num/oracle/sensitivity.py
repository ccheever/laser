"""Require wrong K to fail a specific external test of unmodified exact-color."""
from pathlib import Path
import os
import subprocess

d = Path(os.environ["d"])
src = (d/"num.lsrk").read_text()
for label, old, new, test in [
    ("fast-window", "scale<=f.power:", "scale<=f.power+1:", "decimal_window"),
    ("digit-loop", "for place in 0..<17:", "for place in 0..<16:", "seventeen_digits"),
]:
    assert src.count(old) == 1
    work = d/label
    work.mkdir(exist_ok=True)
    (work/"num.lsrk").write_text(src.replace(old, new))
    subprocess.run([os.environ["LASER"], "build", work/"num.lsrk", "--lean", "--release",
                    "--target=native64", "--emit-abi", work], check=True, stdout=subprocess.DEVNULL)
    subprocess.run(["bash", "oracle/bind.sh"], check=True, env=dict(os.environ, d=str(work)))
    # Unit separators keep paths with spaces intact in Cargo's encoded flags.
    env = dict(os.environ, CARGO_ENCODED_RUSTFLAGS="\x1f".join([
        "-Ldependency="+str(work), "--extern", "num_k="+str(work/"libnum_k.rlib")]))
    result = subprocess.run(["cargo", "test", "--release", "--offline", "--locked", "-j", "1",
                             "--manifest-path", d/"integrated/Cargo.toml", "--target-dir", work/"target",
                             "-p", "exact-color", "--test", "color_edges", "--", "--test-threads=1"],
                            env=env, cwd=os.environ["RUST_TREE"], text=True, capture_output=True)
    log = result.stdout + result.stderr
    (work/"color.log").write_text(log)
    assert result.returncode and f"test {test} ... FAILED" in log and "assertion" in log, log
    print(label, test, "refused")
