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
RAW = ROOT / 'raw/ck1z'
GUARD = ROOT.parent / '_orch/lean-guard.py'
modules = ['CheckCost.Contract.Parts', 'CheckCost.Contract.Bridge',
           'CheckCost.Contract.Keyed', 'CheckCost.Contract.Expressions']
modules += [module for i in range(18) for module in
            [f'CheckCost.Contract.Frames.F{i:02d}.Data', f'CheckCost.Contract.Frames.F{i:02d}']]
modules += ['CheckCost.Contract.Frames']
modules += [f'CheckCost.Contract.Statements.F{i:02d}' for i in range(18)]
modules += ['CheckCost.Contract.Statements', 'CheckCost.Contract.Entry',
            'CheckCost.Contract.Final', 'CheckCost.Contract.Audit', 'CheckCost']
if sys.argv[1:]:
    modules = sys.argv[1:]
for module in modules:
    source = module.replace('.', '/') + '.lean'
    output = PKG / '.lake/build/lib/lean' / (module.replace('.', '/') + '.olean')
    output.parent.mkdir(parents=True, exist_ok=True)
    tag = 'build-' + module
    for suffix in ['.log', '.json', '.console.txt']:
        previous = RAW / (tag + suffix)
        if previous.exists():
            attempt = 1
            while (RAW / (tag + f'.attempt{attempt}' + suffix)).exists(): attempt += 1
            previous.rename(RAW / (tag + f'.attempt{attempt}' + suffix))
    command = ['python3', str(GUARD), str(RAW / (tag + '.log')),
               'lake', 'env', 'lean', '-o', str(output), source]
    record = {'utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
              'command': command, 'cwd': str(PKG),
              'uptime': subprocess.check_output(['uptime'], text=True).strip()}
    start = time.monotonic()
    process = subprocess.Popen(command, cwd=PKG, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                               env={**os.environ, 'LAKE_JOBS': '1', 'LEAN_NUM_THREADS': '1', 'LEAN_GUARD_GB': os.environ.get('LEAN_GUARD_GB', '90' if module.endswith(('Diagnose', 'Conjuncts', 'FrameDiagnosis')) else '32')})
    record['guard_pid'] = process.pid
    (RAW / (tag + '.json')).write_text(json.dumps(record, indent=2)+'\n')
    deadline = datetime.datetime.fromisoformat(os.environ.get('CC0_DEADLINE_UTC', '2026-11-02T20:37:15+00:00'))
    remaining = (deadline-datetime.datetime.now(datetime.timezone.utc)).total_seconds()
    try:
        console, _ = process.communicate(timeout=max(1, remaining))
    except subprocess.TimeoutExpired:
        process.terminate()
        console, _ = process.communicate()
    (RAW / (tag + '.console.txt')).write_text(console)
    print(console, end='', flush=True)
    result = process
    record.update(rc=result.returncode, wall_seconds=time.monotonic()-start)
    (RAW / (tag + '.json')).write_text(json.dumps(record, indent=2)+'\n')
    print(module, result.returncode, flush=True)
    if result.returncode:
        print((RAW / (tag + '.log')).read_text(), flush=True)
        sys.exit(result.returncode)
