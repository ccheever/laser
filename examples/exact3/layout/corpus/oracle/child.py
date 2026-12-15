"""A process double. Never used for live captures or original suites."""
import os
import sys
from pathlib import Path

mode = os.environ['LC_MODE']
assert Path(sys.argv[1]).name == 'browser-page.mjs'
if mode == 'close':
    sys.stdin.close()
    sys.exit(0)
data = sys.stdin.buffer.read()
Path(os.environ['LC_TRACE']).write_bytes(data)
if mode == 'exit':
    sys.exit(3)
if mode == 'bad':
    print('[[1,2,3,4,5]]')
elif mode == 'empty':
    print('[]')
else:
    print('[[0,1,-2,3,4,5],[0,2,3,4,5,6]]')
