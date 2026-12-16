#!/usr/bin/env python3
import os,sys
args=sys.argv[1:]
if '--crate-name' in args:
    root=os.environ['RUNTIME_WORK']
    args.extend(['-L','dependency='+root])
    name=args[args.index('--crate-name')+1]
    for lib in {'exact_core_plan':['runtime_engine'],'exact_core_engine':['runtime_engine'],'exact_kernel_style':['runtime_lookup','runtime_preorder'],'contract_syntax':['syntax_ffi'],'contract_types':['cycles'],
                'contract':['projection','cli_proof_k','cli_k','runtime_driver']}.get(name,[]):
        args.extend(['--extern',lib+'='+root+'/lib'+lib+'.rlib'])
os.execvp(args[0],args)
