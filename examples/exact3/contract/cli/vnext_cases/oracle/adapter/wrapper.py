#!/usr/bin/env python3
"""Substitute only the syntax crate's input path. Keep the tests unmodified."""
import os
import sys
from pathlib import Path

args = sys.argv[1:]
if '--crate-name' in args and args[args.index('--crate-name') + 1] == 'contract_syntax':
    work = Path(os.environ['VNEXT_STAGE'])
    i, = [i for i, a in enumerate(args) if a.endswith('src/lib.rs')]
    args[i] = str(work/'syntax/src/lib.rs')
    args.extend(['--extern', 'vnext_ffi='+str(work/'libvnext_ffi.rlib')])
args.extend(["-L", "dependency="+os.environ["VNEXT_STAGE"]])
os.execvp(args[0], args)
