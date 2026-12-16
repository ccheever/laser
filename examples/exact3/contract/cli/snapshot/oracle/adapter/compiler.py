#!/usr/bin/env python3
"""The CLI unit-test executable alone links the negative-control bindings."""
import os, sys
from pathlib import Path

args=sys.argv[1:]
work=Path(os.environ['CLI_WORK'])
if '--crate-name' in args:
    args+=['-L','dependency='+str(work)]
    if args[args.index('--crate-name')+1]=='contract':
        unit='--test' in args and any(s.endswith('/src/lib.rs') for s in args)
        lib=work/('libprobe_k.rlib' if unit else 'libcli_k.rlib')
        args+=['-L','native='+str(work),'--extern','cli_k='+str(lib)]
os.execvp(args[0],args)
