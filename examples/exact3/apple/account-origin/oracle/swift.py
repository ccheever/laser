"""Serialize swiftc launches by the unmodified fifteen-thread Swift test."""
import os, shutil
from pathlib import Path

def run_swift(work,cargo):
    os.environ['AO_XCRUN']=shutil.which('xcrun')
    tools=work/'limit'
    tools.mkdir(exist_ok=True)
    proxy=tools/'xcrun'
    proxy.write_text('''#!/usr/bin/env python3
import fcntl, os, subprocess, sys
with open(__file__+'.lock','w') as lock:
    fcntl.flock(lock,fcntl.LOCK_EX)
    sys.exit(subprocess.call([os.environ['AO_XCRUN'],*sys.argv[1:]]))
''')
    proxy.chmod(0o755)
    original=os.environ['PATH']
    os.environ['PATH']=str(tools)+os.pathsep+original
    try:
        return cargo('test','--test','host','--','--ignored','--test-threads=1')
    finally:
        os.environ['PATH']=original
