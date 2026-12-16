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
committed = '--committed' in sys.argv
source = Path('oracle/vectors/stock.txt') if committed else scratch / 'answers'
focus = sys.argv[sys.argv.index('--focus')+1] if '--focus' in sys.argv else None
# The full stage replays all families. The first stage only needs direct
# vectors for this file. Shared dependencies can affect every family.
families = {
    'images.lsrk':'batch image image_read draw_wire',
    'collections.lsrk':'collection reason origin collection_id',
    'viewport.lsrk':'view defaults',
    'bindings.lsrk':'view scroll collection_id shown issue draw defaults',
}
selected = []
for row in source.read_text().splitlines():
    op, *fields = row.split()
    if focus in families and op not in families[focus].split(): continue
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
    selected.append(row)
    blob = bytes.fromhex(fields.pop()[1:]) if fields[-1].startswith('x') else b''
    payload = struct.pack('<' + 'Q'*len(fields), *map(int, fields)) + blob
    if len(chunks[-1]) + len(payload) > 12000:
        chunks.append(bytearray())
    chunks[-1] += struct.pack('<BI', codes.index(op), len(payload)) + payload
    totals[op] += 1
if small: (scratch/'sample.txt').write_text('\n'.join(selected)+'\n')
out = 'stock.lsrk' if committed else ('small.lsrk' if small else 'replay.lsrk')
suite = Path(out).stem
with (scratch / out).open('w') as f:
    for i,chunk in enumerate(chunks):
        data = ''.join(f'\\x{x:02x}' for x in chunk)
        print(f'pub fn test_ea_{suite}_{i}() -> bool:',file=f)
        print('\tfacets no_gc, fuel',file=f)
        print(f'\treturn ea_replay(b"{data}")',file=f)
print(dict(totals),len(chunks),'replay chunks')
