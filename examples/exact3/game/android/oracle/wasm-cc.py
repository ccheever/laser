#!/usr/bin/env python3
"""Lower overlapping row copies to memory.copy without libc."""
import os
import sys
compiler = os.environ.get('LA_WASM_CLANG') or 'clang'
os.execvp(compiler, [compiler, '-mbulk-memory', *sys.argv[1:]])
