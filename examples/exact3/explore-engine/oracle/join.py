"""Use the same graph for Lean, replay, Wasm and mutation sampling."""
from pathlib import Path
import re

def source():
    pieces = [Path(f).read_text() for f in Path('oracle/order').read_text().splitlines()]
    return '\n'.join(re.sub(r'(?m)^from "[^"]+" import [^\n]+','',p) for p in pieces)

def cases():
    return ''.join(Path('oracle',p).read_text() for p in
                   ['private.lsrk','misuse.lsrk','vectors.txt','internal.txt'])
