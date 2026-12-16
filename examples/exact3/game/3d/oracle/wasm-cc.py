#!/usr/bin/env python3
"""Lower overlapping row copies to memory.copy in freestanding Wasm."""
import os
import sys

clang = os.environ['G3_WASM_CLANG']
os.execvp(clang, [clang, '-mbulk-memory', *sys.argv[1:]])
