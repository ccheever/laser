#!/usr/bin/env python3
"""Supply the generated library only to contract-lower."""
import os, sys
args=sys.argv[1:]
if '--crate-name' in args and args[args.index('--crate-name')+1]=='contract_lower':
    args.extend(['--extern','cl_ffi='+os.environ['CL_FFI']])
args.extend(['-L','dependency='+os.path.dirname(os.environ['CL_FFI'])])
os.execvp(args[0],args)
