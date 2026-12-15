"""Frame each stock answer as [tag, payload length, little endian words, blob].
Keep the order of all calls. Chunk only at record boundaries for Pilot.
"""
from collections import Counter
from pathlib import Path
import os
import struct

scratch = Path(os.environ['LANE_ROOT']) / 'scratch'
codes = ['arrival','mint','check','admit','scene','view','text','scroll','draw',
         'collection','reason','image','wire','shown','issue','mapping','defaults']
totals = Counter()
chunks = [bytearray()]
for row in (scratch / 'answers').read_text().splitlines():
    op, *fields = row.split()
    blob = bytes.fromhex(fields.pop()[1:]) if fields[-1].startswith('x') else b''
    payload = struct.pack('<' + 'Q'*len(fields), *map(int, fields)) + blob
    if len(chunks[-1]) + len(payload) > 12000:
        chunks.append(bytearray())
    chunks[-1] += struct.pack('<BI', codes.index(op), len(payload)) + payload
    totals[op] += 1
with (scratch / 'replay.lsrk').open('w') as f:
    for i,chunk in enumerate(chunks):
        data = ''.join(f'\\x{x:02x}' for x in chunk)
        print(f'pub fn test_ea_replay_{i}() -> bool:',file=f)
        print('\tfacets no_gc, fuel',file=f)
        print(f'\treturn ea_replay(b"{data}")',file=f)
print(dict(totals),len(chunks),'replay chunks')
