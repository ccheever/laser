#!/usr/bin/env python3
"""Serialize swiftc invocations from the host tests' concurrent workers."""
import fcntl, os, subprocess, sys

with open(os.environ['AA_LIB']+'/swift.lock','w') as lock:
    fcntl.flock(lock,fcntl.LOCK_EX)
    sys.exit(subprocess.call([os.environ['AA_XCRUN'],*sys.argv[1:]]))
