#!/usr/bin/env python3
"""Give only the scratch copy of the publisher its linked K bindings."""
import os,sys
args=sys.argv[1:]
args+=["-Ldependency="+os.path.dirname(os.environ["PUBLICATION_LIB"])]
if '--crate-name' in args and args[args.index('--crate-name')+1]=='exact_static_web':
    args+=['--extern','publication='+os.environ['PUBLICATION_LIB']]
os.execvp(args[0],args)
