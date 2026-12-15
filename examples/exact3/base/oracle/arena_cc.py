#!/usr/bin/env python3
"""Supply the vector replay's extra include to the configured Wasm clang."""
import os
import sys

cc = os.environ["BASE_CLANG"]
os.execvp(cc, [cc, "-include", os.environ["BASE_ARENA_HEADER"], *sys.argv[1:]])
