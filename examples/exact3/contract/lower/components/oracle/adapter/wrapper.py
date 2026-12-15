#!/usr/bin/env python3
import os, sys
args=sys.argv[1:]
if '--crate-name' in args:
    lib=os.environ['CL_COMPONENTS_LIB']
    args+=['-L','dependency='+lib]
    if args[args.index('--crate-name')+1]=='contract_lower':
        args+=['--extern','cl_ffi='+lib+'/libcl_ffi.rlib']
os.execv(args[0],args)
