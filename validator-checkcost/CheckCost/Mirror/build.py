#!/usr/bin/env python3
"""[observed] Build only local modules; lake env never asks for dependency builds."""
import datetime
import json
import os
from pathlib import Path
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
PKG = HERE.parents[1]
ROOT = PKG.parent
RAW = ROOT / 'raw/ck1m'
GUARD = ROOT.parent / '_orch/lean-guard.py'
modules = ['CheckCost.Mirror.' + n for n in
           ['Transport', 'Tactics', 'Recipes', 'Expressions', 'Statements',
            'Control', 'Function', 'Snapshots', 'Audit']]
if sys.argv[1:]:
    modules = sys.argv[1:]
for module in modules:
    source = module.replace('.', '/') + '.lean'
    output = PKG / '.lake/build/lib/lean' / (module.replace('.', '/') + '.olean')
    output.parent.mkdir(parents=True, exist_ok=True)
    tag = 'build-' + module
    command = ['python3', str(GUARD), str(RAW / (tag + '.log')),
               'lake', 'env', 'lean', '-o', str(output), source]
    record = {'utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
              'command': command, 'cwd': str(PKG),
              'uptime': subprocess.check_output(['uptime'], text=True).strip()}
    start = time.monotonic()
    result = subprocess.run(command, cwd=PKG,
                            env={**os.environ, 'LAKE_JOBS': '1', 'LEAN_NUM_THREADS': '1'})
    record.update(rc=result.returncode, wall_seconds=time.monotonic()-start)
    (RAW / (tag + '.json')).write_text(json.dumps(record, indent=2)+'\n')
    print(module, result.returncode, flush=True)
    if result.returncode:
        print((RAW / (tag + '.log')).read_text(), flush=True)
        sys.exit(result.returncode)
