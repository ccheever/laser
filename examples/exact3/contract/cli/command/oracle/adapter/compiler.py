#!/usr/bin/env python3
import os
import sys

args = sys.argv[1:]
if '--crate-name' in args and args[args.index('--crate-name')+1]=='contract':
    args += ['-L', 'native='+os.environ['COMMAND_WORK']]
os.execvp(args[0],args)
