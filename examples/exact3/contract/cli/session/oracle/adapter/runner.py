#!/usr/bin/env python3
"""Run all selected cases, isolating a known abort so every case can run."""
from pathlib import Path
import os
import subprocess
import sys

exe,*filters=sys.argv[1:]
if not Path(exe).name.startswith('it-'):
    os.execv(exe,[exe,*filters])
listing=subprocess.check_output([exe,*filters,'--list'],text=True)
names=[s[:-6] for s in listing.splitlines() if s.endswith(': test')]
case='stack_depth::deep_whens_fit_a_small_stack'
if case not in names:
    os.execv(exe,[exe,*filters])
assert names.count(case)==1
print('Selected',len(names),'it cases including one isolated stack check',flush=True)
rest=[name for name in names if name!=case]
main=subprocess.call([exe,'--exact',*rest]) if rest else 0
print('Isolated test',case,flush=True)
status=subprocess.call([exe,'--exact',case])
if status<0:
    print('Aborted test',case,'signal',-status,flush=True)
raise SystemExit(1 if main or status else 0)
