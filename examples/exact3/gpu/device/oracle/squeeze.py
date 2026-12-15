"""Write tests/squeeze.lsrk: chosen validation packets from the corpus as K byte literals.

Run once from the crate directory with S set to the check output that holds `vectors`.
Picks are corpus vector IDs (see cases.tsv): a valid dispatch with one and with two
bound storage buffers, a write-only compute pass, a draw with two uniform buffers, a
storage texture binding, a mip attachment and a 64-entry layout and group.
Vector 37208 (two accepted frames with 21 saved answers) pins the recorder's
visited and kept counts.
"""
import os, struct, sys
from pathlib import Path
picks = [63763, 63760, 63766, 63815, 63850, 63855, 63858]
data = (Path(os.environ['S']) / 'vectors').read_bytes()
i = n = 0
found = {}
answers = {}
while i < len(data):
    kind, a, b = struct.unpack_from('<III', data, i)
    if n in picks or n == 37208:
        assert kind == 3
        found[n] = data[i + 12:i + 12 + a]
        answers[n] = data[i + 12 + a:i + 12 + a + b]
    i += 12 + a + b
    n += 1
lines = [Path('oracle/squeeze.head.lsrk').read_text()]
# One test per packet and arm: Pilot gives each test entry its own fuel.
for v in picks:
    lit = ''.join(f'\\x{c:02x}' for c in found[v])
    for arm in range(2):
        lines.append(f'pub fn test_gd_squeeze_{v}_{arm}() -> bool:\n\tfacets no_gc, fuel\n'
                     '\tvar w: FixedArray[u32, 4096]=fixed_new()\n\tvar copy: FixedArray[u32, 4096]=fixed_new()\n'
                     f'\treturn gd_squeeze(edit w: w.as_mut_slice(), edit copy: copy.as_mut_slice(), src: b"{lit}", arm: {arm})\n\n')
v = 63850
lit = ''.join(f'\\x{c:02x}' for c in found[v])
lines.append(f'pub fn test_gd_submit_squeeze_{v}() -> bool:\n\tfacets no_gc, fuel\n'
             '\tvar w: FixedArray[u32, 4096]=fixed_new()\n'
             f'\treturn gd_submit_squeeze(edit w: w.as_mut_slice(), src: b"{lit}")\n\n')
v = 37208
lit = ''.join(f'\\x{c:02x}' for c in found[v])
ans = ''.join(f'\\x{c:02x}' for c in answers[v])
lines.append(f'pub fn test_gd_submit_runs_{v}() -> bool:\n\tfacets no_gc, fuel\n'
             '\tvar w: FixedArray[u32, 16384]=fixed_new()\n'
             f'\treturn gd_submit_runs(edit w: w.as_mut_slice(), src: b"{lit}", want: b"{ans}")\n\n')
Path('tests/squeeze.lsrk').write_text(''.join(lines).rstrip('\n')+'\n')
