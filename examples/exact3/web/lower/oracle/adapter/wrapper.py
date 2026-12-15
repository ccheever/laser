#!/usr/bin/env python3
import os,sys
lib=os.environ['LOWER_LIB']
args=sys.argv[1:]+['-L','dependency='+lib]
if 'exact_static_web' in args:
    args+=['--extern','lower_abi='+lib+'/liblower_abi.rlib']
os.execvp(args[0],args)
