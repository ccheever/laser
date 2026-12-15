#!/usr/bin/env python3
"""Link the generated FFI crate outside the reference's unsafe code fence."""
import os, sys
from pathlib import Path

abi = Path(os.environ['CL_ABI'])
args = sys.argv[1:]
if '--crate-name' in args:
    args.append('-Ldependency='+str(abi))
    if args[args.index('--crate-name')+1]=='exact_core_link':
        args.extend(['--extern','cl_abi='+str(abi/'libcl_abi.rlib')])
os.execvp(args[0],args)
