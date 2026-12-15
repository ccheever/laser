"""Compile each mutation and link the same comparison and scale driver."""
import os
import shlex
import subprocess
from pathlib import Path

S = Path(os.environ["S"])
work = S / "mutants"
work.mkdir(exist_ok=True)
original = (S / "gm.lsrk").read_text()
libs = shlex.split((S / "native-libs").read_text())
failed = []
for line in Path("oracle/mutations.tsv").read_text().splitlines():
    name, old, new = line.split("\t")
    old, new = (v.replace("\\n", "\n").replace("\\t", "\t") for v in (old, new))
    assert old in original, name
    k = work / "mutant.lsrk"
    k.write_text(original.replace(old, new, 1) + "\n" + Path("tests.lsrk").read_text()
                 + "\n" + Path("boundaries.lsrk").read_text())
    with (work / (name + ".log")).open("wb") as log:
        subprocess.run([os.environ["LASER"], "build", k, "--dev", "--target=native64",
                        "--lean", "--static-lib", work / "libgm.a"],
                       stdout=log, stderr=subprocess.STDOUT, check=True)
        subprocess.run(["clang", S / "librunner.a", work / "libgm.a", *libs,
                        "-o", work / "run"], check=True)
        result = subprocess.run([work / "run"], capture_output=True, timeout=45)
        log.write(result.stdout + result.stderr)
    killed = result.returncode != 0 and (
        b"mismatch #" in result.stderr or b"scale.rs:" in result.stderr or b"private K boundary failure" in result.stderr)
    if name == "a-vk-name-nul":
        result = subprocess.run([os.environ["LASER"], "test", k], capture_output=True)
        (work / "map-test.log").write_bytes(result.stdout + result.stderr)
        killed = result.returncode != 0 and b"FAIL test_gm_map_nul" in result.stdout + result.stderr
    print(name, "refused" if killed else "survived", flush=True)
    if not killed:
        failed.append(name)
assert not failed, failed
