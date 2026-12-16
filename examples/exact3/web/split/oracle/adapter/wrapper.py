#!/usr/bin/env python3
import os,sys
args=sys.argv[1:]
library=os.environ['SPLIT_LIB']
args.extend(['-L','dependency='+library])
if 'exact_static_web' in args:
    args.extend(['--extern','split_k='+library+'/libsplit_k.rlib'])
os.execvp(args[0],args)
