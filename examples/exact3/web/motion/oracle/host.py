"""Use the system linker for native Darwin test executables.

The clang driver selected for Laser may otherwise hand the new SDK's
libSystem.tbd to an older ld64.lld. Leave Wasm, codegen and sanitizer flags
intact. Limit the change to the test process and its descendants.
"""
import os
from pathlib import Path
import shutil
import sys


def test_environment(tmp):
    env = os.environ.copy()
    if sys.platform == 'darwin':
        folder = Path(tmp)/'host-tools'
        folder.mkdir(exist_ok=True)
        driver = folder/'clang'
        env['WM_CLANG'] = shutil.which('clang')
        driver.write_text('''#!/usr/bin/env python3
import os, sys
args = sys.argv[1:]
if not any('wasm' in a for a in args):
    args = [a for a in args if a != '-fuse-ld=lld']
clang = os.environ['WM_CLANG']
os.execv(clang, [clang] + args)
''')
        driver.chmod(0o755)
        env['PATH'] = str(folder)+os.pathsep+env['PATH']
    return env
