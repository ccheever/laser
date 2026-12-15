"""limit.py SECONDS OUT CMD...: run CMD with stdout to OUT; fail instead of hanging past SECONDS."""
import subprocess, sys
seconds, out, cmd = float(sys.argv[1]), sys.argv[2], sys.argv[3:]
with open(out, "w") as f:
    try:
        r = subprocess.run(cmd, stdout=f, timeout=seconds)
    except subprocess.TimeoutExpired:
        sys.exit(f"limit.py: {cmd[0]} ran past {seconds:.0f} s")
sys.exit(r.returncode)
