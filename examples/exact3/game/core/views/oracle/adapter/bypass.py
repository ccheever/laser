from pathlib import Path
import subprocess
import sys
probe = sys.argv[1]
subprocess.run([probe, "0"], check=True, timeout=60)
for i, name in enumerate(Path("entry-names").read_text().splitlines()):
    proc = subprocess.run([probe, str(1 << i)], timeout=60, capture_output=True, text=True)
    if proc.returncode != 42 or f"missing {name}" not in proc.stdout.splitlines():
        raise RuntimeError((name, proc.returncode, proc.stdout, proc.stderr))
    print("refused", name)
