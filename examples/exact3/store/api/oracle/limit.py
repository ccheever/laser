"""Run one check stage, including its descendants, under a wall-clock limit."""
import os
import signal
import subprocess
import sys

seconds = int(sys.argv[1])
command = sys.argv[2:]
child = subprocess.Popen(command, start_new_session=True)
try:
    sys.exit(child.wait(timeout=seconds))
except subprocess.TimeoutExpired:
    print(f"Timed out after {seconds}s running {' '.join(command)}", file=sys.stderr)
    os.killpg(child.pid, signal.SIGKILL)
    child.wait()
    sys.exit(124)
