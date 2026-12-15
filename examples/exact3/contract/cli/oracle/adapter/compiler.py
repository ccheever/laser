#!/usr/bin/env python3
"""Supply prebuilt bindings without changing the workspace lockfile."""
import os
import sys
from pathlib import Path

args = sys.argv[1:]
work = Path(os.environ['CLI_WORK'])
if '--crate-name' in args:
    args.extend(['-L', 'dependency='+str(work)])
    contract = args[args.index('--crate-name')+1] == 'contract'
    if (work/'schema.args').is_file():
        schema=(work/'schema.args').read_text().splitlines()
        args.extend(schema if contract else schema[2:])
    if contract:
        args.extend(['-L','native='+str(work),'--extern', 'cli_k='+str(work / 'libcli_k.rlib')])
os.execvp(args[0], args)
