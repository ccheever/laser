#!/usr/bin/env python3
"""Supply the generated safe Rust bindings to Contract alone."""
import os
import sys
from pathlib import Path
args=sys.argv[1:]
if "--crate-name" in args: args.extend(["-L","dependency="+os.environ["MF_WORK"]])
if '--crate-name' in args and args[args.index('--crate-name')+1]=='contract':
    args.extend(['--extern','manifest_k='+str(Path(os.environ['MF_WORK'])/'libmanifest_k.rlib')])
os.execvp(args[0],args)
