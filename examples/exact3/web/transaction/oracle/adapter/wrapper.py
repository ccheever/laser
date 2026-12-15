#!/usr/bin/env python3
import os,sys
args=sys.argv[1:]
directory=os.environ['TX_LIB']
args+=['-L','dependency='+directory]
if 'exact_static_web' in args:
    args+=['--extern','transaction_k='+directory+'/libtransaction_k.rlib']
os.execvp(args[0],args)
