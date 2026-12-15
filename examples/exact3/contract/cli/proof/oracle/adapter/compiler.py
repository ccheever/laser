#!/usr/bin/env python3
import os,sys
args=sys.argv[1:]
if '--crate-name' in args:
    work=os.environ['PROOF_WORK']
    args += ['-L','dependency='+work]
    if args[args.index('--crate-name')+1]=='contract':
        args+=['--extern','cli_proof_k='+work+'/libcli_proof_k.rlib']
os.execvp(args[0],args)
