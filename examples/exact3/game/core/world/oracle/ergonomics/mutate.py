"""Require a completed mismatching replay on the real map vectors."""
from pathlib import Path
import os
import subprocess

here = Path(__file__).resolve().parent
body = Path('wide_driver.lsrk').read_text()
edits = {
    'high': ('pos: 8, word: as_u32(v>>32)', 'pos: 8, word: 0'),
    'increment': ('values.at(prior.slot)+7', 'values.at(prior.slot)+6'),
    'existing': ('values.at(n)+3', 'values.at(n)+4'),
    'absent': ('values[n+2]=50000', 'values[n+2]=50001'),
    'parity': ('r.key%2==0 and r.key<20', 'r.key%2==1 and r.key<20'),
    'edge': ('and r.key<20:', 'and r.key<=20:'),
    'unit': ('if state.unit!=0: t.command=7', 'if state.unit!=0: t.command=8'),
    'poison': ('return state.poison==0 or state.fault==1', 'return state.poison<=1 or state.fault==1'),
    'initial': ('t.command=2\n\t\t\tt.poison=0', 't.command=2\n\t\t\tt.poison=1'),
    'predicate': ('s.rejected=s.rejected+1', 's.rejected=s.rejected+0'),
    'defer': ('if s.pending!=0: s.command=1', 'if s.pending!=0: s.command=3'),
    'keep': ('keep: b"\\x01\\x00\\x01"', 'keep: b"\\x01\\x01\\x00"'),
}
for name, (old, new) in edits.items():
    assert body.count(old) == 1, (name, old)
    Path('changed.lsrk').write_text(body.replace(old, new))
    with Path('wide-change-'+name+'.log').open('w') as stream:
        subprocess.run([os.environ['LASER'], 'build', 'changed.lsrk', '--lean', '--release',
                        '--target=wasm32', '-o', 'changed.wasm'], check=True,
                       stdout=stream, stderr=subprocess.STDOUT)
        subprocess.run(['node', here/'wasm.mjs', 'changed.wasm'], check=True,
                       stdout=stream, stderr=subprocess.STDOUT)
    print('rejected', name, flush=True)
