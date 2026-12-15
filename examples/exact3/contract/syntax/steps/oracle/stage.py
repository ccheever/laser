"""Fail unless every vendored base file equals the newest published snapshot (R13)."""
from pathlib import Path
import subprocess, sys
src=Path(__file__).resolve().parents[2]
base=src.parents[1]/'base'
# The lead owns vendor/base. Report the snapshot of each file and refuse
# an edited or older copy instead of upgrading it silently.
subprocess.run([sys.executable,str(base/'refresh.py'),str(src/'vendor/base')],check=True)
