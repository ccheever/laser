#!/usr/bin/env python3
import os, sys
lib=os.environ['WEB_SURFACES_LIB']
args=sys.argv[1:]+['-L','dependency='+lib]
if '--test' in args: args.append('-Cstrip=symbols')
if 'exact_static_web' in args: args+=['--extern','surfaces='+lib+'/libsurfaces.rlib']
os.execvp(args[0],args)
