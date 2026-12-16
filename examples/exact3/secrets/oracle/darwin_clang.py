#!/usr/bin/env python3
"""Use the SDK's native linker for C tests. Leave Wasm on the selected LLVM."""
import os
import sys

args = sys.argv[1:]
native = '-fuse-ld=lld' in args and not any('wasm32' in arg for arg in args)
compiler = os.environ['SECRETS_APPLE_CLANG' if native else 'SECRETS_LLVM_CLANG']
if native:
    args.remove('-fuse-ld=lld')
os.execv(compiler, [compiler, *args])
