#!/usr/bin/env python3
"""Add the generated rlib directory without rebuilding third-party crates."""
import os, sys
args=sys.argv[1:]
if '--crate-name' in args:
    args+=['-L','dependency='+os.environ['DESIGN_LIB']]
    if args[args.index('--crate-name')+1]=='contract_lower':
        args+=['--extern','design_ffi='+os.environ['DESIGN_LIB']+'/libdesign_ffi.rlib']
os.execv(args[0],args)
