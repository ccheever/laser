from pathlib import Path
import subprocess
import sys
probe = sys.argv[1]
baseline = subprocess.run([probe, "0"], timeout=60, capture_output=True, text=True)
if baseline.returncode:
    raise RuntimeError(("baseline", baseline.returncode, baseline.stdout, baseline.stderr))
if baseline.stdout != Path("call-sites").read_text():
    raise RuntimeError(("site mismatch", baseline.stdout))
Path("observed-sites").write_text(baseline.stdout)
for i, name in enumerate(Path("entry-names").read_text().splitlines()):
    proc = subprocess.run([probe, str(1 << i)], timeout=60, capture_output=True, text=True)
    if proc.returncode != 42 or "behavior failed" not in proc.stdout.splitlines():
        raise RuntimeError((name, proc.returncode, proc.stdout, proc.stderr))
    print("refused", name)
