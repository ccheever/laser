#!/usr/bin/env python3
import sys, os
args=sys.argv[1:]
if '--crate-name' in args:
    directory=os.environ['ANATOMY_FFI']
    args+=['-L','dependency='+directory]
    if args[args.index('--crate-name')+1]=='contract_lower':
        args+=['--extern','cl_ffi='+directory+'/libcl_ffi.rlib']
os.execv(args[0],args)
