#!/usr/bin/env python3
"""Use the system linker's default search paths for the laser test drivers."""
import os,sys
cc=os.environ['IMAGE_CLANG']
os.execv(cc,[cc]+[arg for arg in sys.argv[1:] if arg!='-fuse-ld=lld'])
