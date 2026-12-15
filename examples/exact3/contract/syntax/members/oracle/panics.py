"""The release reference aborts on panic. Check its diagnostic in a child."""
import resource
import subprocess

resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
checks = [
    ("vectors", "bad-cut", "out of range"),
    ("adapted", "bad-cut", "invalid splice cut"),
    ("adapted", "oversize", "argument index exceeds u32"),
]
for driver, case, reason in checks:
    run = subprocess.run(["./" + driver, case], capture_output=True, text=True)
    assert run.returncode and "panicked at" in run.stderr and reason in run.stderr, run
print(len(checks), "expected panics")
