#!/usr/bin/env python3
"""Add the generated rlib directory without rebuilding third-party crates."""
import os, sys
args=sys.argv[1:]
if '--crate-name' in args:
    args+=['-L','dependency='+os.environ['CL_EXPRESSIONS_LIB']]
    if args[args.index('--crate-name')+1]in ('contract_lower','contract_types','expressions_harvest'):
        args+=['--extern','cl_ffi='+os.environ['CL_EXPRESSIONS_LIB']+'/libcl_ffi.rlib']
os.execvp(args[0],args)
