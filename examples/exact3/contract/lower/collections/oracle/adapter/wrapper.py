#!/usr/bin/env python3
"""Supply the generated library to contract-lower and its checked collection inputs."""
import os, sys
args=sys.argv[1:]
if '--crate-name' in args and args[args.index('--crate-name')+1] in ('contract_lower','contract_types'):
    args.extend(['--extern','cl_ffi='+os.environ['CL_FFI']])
args.extend(['-L','dependency='+os.path.dirname(os.environ['CL_FFI'])])
os.execvp(args[0],args)
