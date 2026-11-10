#!/usr/bin/env python3
"""Local log guard: owns only the process group it launches."""
import os, signal, subprocess, sys
from pathlib import Path
log, *command = sys.argv[1:]
Path(log).parent.mkdir(parents=True, exist_ok=True)
with open(log, 'w') as output:
    child = subprocess.Popen(command, stdout=output, stderr=subprocess.STDOUT,
                             start_new_session=True)
    def stop(sig, frame):
        os.killpg(child.pid, sig)
    signal.signal(signal.SIGTERM, stop)
    signal.signal(signal.SIGINT, stop)
    sys.exit(child.wait())
