#!/usr/bin/env python3
import os,sys
args=sys.argv[1:]
if '--crate-name' in args:
    directory=os.environ['CL_ATTRIBUTES_LIB']
    args+=['-L','dependency='+directory]
    if args[args.index('--crate-name')+1]=='contract_lower':
        args+=['--extern','cl_ffi='+directory+'/libcl_ffi.rlib']
os.execvp(args[0],args)
