#!/usr/bin/env python3
"""Use Wasm memory.copy for overlapping copies of the walk checkpoint."""
import os
import sys

clang = os.environ.get("FS_WASM_CLANG") or "clang"
os.execvp(clang, [clang, "-mbulk-memory", *sys.argv[1:]])
