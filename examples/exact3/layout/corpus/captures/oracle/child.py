"""Scripted local pipe peer for the extra differential only."""
import os
import sys
from pathlib import Path

script=Path(sys.argv[1]).name
assert script in ('browser-v2.mjs','browser.mjs','browser-columns.mjs')
root=Path(os.environ['LC_CHILD'])
mode=(root/'mode').read_text()
if mode=='eof': sys.exit()
print(('ready' if script=='browser-v2.mjs' else '[13,11]') if mode!='startup' else 'unexpected',flush=True)
for line in sys.stdin.buffer:
    with (root/'trace').open('ab') as stream: stream.write(line)
    if mode=='close': break
    print(mode,flush=True)
