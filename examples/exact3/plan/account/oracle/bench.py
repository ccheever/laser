"""Write the three named account workloads and the joined K benchmark.

usage: bench.py ENVELOPE_BIN OUT_DIR, where ENVELOPE_BIN is envelope.rs's
output. W1 is the account fixture's plan (the image decode_account
yields), W2 its account frame and W3 the items paged frame with a body
cursor. Build OUT_DIR/bench.lsrk with `laser build --release --static-lib
libbench.a --emit-abi benchabi`, then bench.rs against the exact_plan
rlib the contract build links with -C opt-level=3 -C panic=abort, and run
`bench 2000 31` pinned to one core.
"""
from pathlib import Path
import struct
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/'codec/oracle'))
sys.path.insert(0, str(here))
from source import source
from envelopes import records

data = Path(sys.argv[1]).read_bytes()
out = Path(sys.argv[2])
found = {}
for name, op, status, _, raw in records(data):
    i = 0

    def take():
        global i
        n = struct.unpack_from('<I', raw, i)[0]
        i += 4
        b = raw[i:i+n]
        i += n
        return b
    take()
    reader, admission = raw[i+1], raw[i+2]
    i += 3
    frame = take()
    take()
    if status:
        continue
    i += 1
    if name == 'account' and op == 1 and reader == 1 and admission == 0:
        found['W1'] = take()
        found['W2'] = frame
    if name == 'items#frame' and op == 4 and admission == 0:
        found['W3'] = frame
assert set(found) == {'W1', 'W2', 'W3'}, found.keys()
for w, b in found.items():
    (out/(w+'.bin')).write_bytes(b)
(out/'bench.lsrk').write_text(source((here/'bench.lsrk').read_text()))
