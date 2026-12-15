"""Frame each stock answer as [tag, payload length, little endian words, blob].
Keep the order of all calls. Chunk only at record boundaries for Pilot.
"""
from collections import Counter
from pathlib import Path
import os
import sys
import struct

scratch = Path(os.environ['EA_BUILD'])
codes = ['arrival','mint','check','admit','scene','view','text','scroll','draw',
         'collection','reason','image','wire','shown','issue','mapping','defaults','location','collection_id','batch','sip','origin','image_read','draw_wire','request','time_read']
totals = Counter()
methods = Counter()
chunks = [bytearray()]
small = "--small" in sys.argv
for row in (scratch / 'answers').read_text().splitlines():
    op, *fields = row.split()
    if small and op == "request":
        methods[fields[0]] += 1
        if methods[fields[0]] > 2: continue
    if small and op == "issue":
        # Keep unequal owner/ticket and each recovery class even when the
        # first test allocates ten thousand matching pairs.
        group=(fields[1]==fields[2],fields[3])
        methods[group] += 1
        if methods[group] > 6: continue
    if small and op in ('mint','check','admit','scene','arrival') and totals[op] >= 6:
        continue
    blob = bytes.fromhex(fields.pop()[1:]) if fields[-1].startswith('x') else b''
    payload = struct.pack('<' + 'Q'*len(fields), *map(int, fields)) + blob
    if len(chunks[-1]) + len(payload) > 12000:
        chunks.append(bytearray())
    chunks[-1] += struct.pack('<BI', codes.index(op), len(payload)) + payload
    totals[op] += 1
with (scratch / ('small.lsrk' if small else 'replay.lsrk')).open('w') as f:
    for i,chunk in enumerate(chunks):
        data = ''.join(f'\\x{x:02x}' for x in chunk)
        print(f'pub fn test_ea_replay_{i}() -> bool:',file=f)
        print('\tfacets no_gc, fuel',file=f)
        print(f'\treturn ea_replay(b"{data}")',file=f)
print(dict(totals),len(chunks),'replay chunks')
