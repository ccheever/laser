#!/usr/bin/env python3
"""[observed] Compile only this package's modules, serially, without Lake build."""
import os
from pathlib import Path
import subprocess
import sys

PKG = Path(__file__).resolve().parent
ROOT = PKG.parent
GUARD = ROOT.parent / '_orch/lean-guard.py'
modules = ['CheckCost.Lz4.Table', 'CheckCost.Lz4.Tree']
modules += [line.split()[1] for line in (PKG / 'CheckCost.lean').read_text().splitlines()]
modules += ['CheckCost', 'CheckCost.Lz4.Audit']
if sys.argv[1:]:
    modules = sys.argv[1:]
for module in modules:
    source = module.replace('.', '/') + '.lean'
    output = PKG / '.lake/build/lib/lean' / (module.replace('.', '/') + '.olean')
    output.parent.mkdir(parents=True, exist_ok=True)
    log = ROOT / 'raw/ck1a' / ('build-' + module + '.log')
    command = ['python3', str(GUARD), str(log), 'lake', 'env', 'lean', '-o', str(output), source]
    print(module, flush=True)
    result = subprocess.run(command, cwd=PKG,
                            env={**os.environ, 'LAKE_JOBS': '1', 'LEAN_NUM_THREADS': '1'})
    if result.returncode:
        print(log.read_text(), flush=True)
        sys.exit(result.returncode)
