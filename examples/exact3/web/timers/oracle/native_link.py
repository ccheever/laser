#!/usr/bin/env python3
"""Preserve all compile and sanitizer flags, using clang's SDK linker."""
import os
import sys

clang = os.environ["TIMER_CLANG"]
os.execv(clang, [clang, *(a for a in sys.argv[1:] if a != "-fuse-ld=lld")])
