#!/usr/bin/env python3
"""Keep generated unsafe bindings outside the motion facade's safe crate."""
import os,sys
args=sys.argv[1:]
if '--crate-name' in args:
    if args[args.index('--crate-name')+1]=='exact_motion':
        args.extend(['--extern','laser_motion='+os.environ['MOTION_RLIB']])
os.execvp(args[0],args)
