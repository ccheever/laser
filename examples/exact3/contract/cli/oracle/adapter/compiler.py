#!/usr/bin/env python3
"""Supply prebuilt bindings without changing the workspace lockfile."""
import os
import sys
from pathlib import Path

args = sys.argv[1:]
work = Path(os.environ['CLI_WORK'])
if '--crate-name' in args:
    args.extend(['-L', 'dependency='+str(work)])
    if args[args.index('--crate-name')+1] == 'contract':
        args.extend(['--extern', 'cli_k='+str(work / 'libcli_k.rlib')])
os.execvp(args[0], args)
