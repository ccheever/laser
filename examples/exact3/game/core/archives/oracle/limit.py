"""limit.py [--both] SECONDS OUT CMD...: run CMD with stdout (and with --both,
stderr too) to OUT; fail instead of hanging past SECONDS."""
import subprocess, sys
args = sys.argv[1:]
both = args[0] == "--both"
if both:
    args = args[1:]
seconds, out, cmd = float(args[0]), args[1], args[2:]
with open(out, "w") as f:
    try:
        r = subprocess.run(cmd, stdout=f, stderr=subprocess.STDOUT if both else None, timeout=seconds)
    except subprocess.TimeoutExpired:
        sys.exit(f"limit.py: {cmd[0]} ran past {seconds:.0f} s")
sys.exit(r.returncode)
