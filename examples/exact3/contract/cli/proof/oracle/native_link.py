#!/usr/bin/env python3
"""Use Apple's native linker on SDKs whose TAPI targets lld cannot read."""
import os, sys
args=sys.argv[1:]
if not any('wasm' in arg for arg in args):
    args=[arg for arg in args if arg!='-fuse-ld=lld']
os.execv(os.environ['PROOF_CLANG'],['clang',*args])
