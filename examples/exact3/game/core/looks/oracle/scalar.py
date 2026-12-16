"""Shared Core ownership for a u32 instance and its typed projection."""
import os, subprocess, sys
from pathlib import Path
here = Path(__file__).resolve().parent
core = here.parents[1]
sys.path.append(str(core/'oracle'))
from shared import internal

def providers():
    return ''.join(internal(core/'shared'/(part+'.lsrk'))+'\n'
                   for part in ('look_buffer','equality','boxes','payload','declaration','typed','instance'))

def dispatch():
    return ''.join(internal(core/'shared'/(part+'.lsrk'))+'\n'
                   for part in ('lerp','until'))

def index():
    return ''.join(internal(core/'shared'/(part+'.lsrk'))+'\n'
                   for part in ('banks','meter'))

def codec(*,isolated=False):
    records=internal(core/'shared/records.lsrk')
    if isolated:
        # The seeded codec workspace ends with the original diagnostic
        # records. Sorting and field iteration are separate consumers.
        at=records.index('record GdsFragment:')
        records=records[:at]+records[at:].split('\n\n',1)[0]+'\n'
    return records+'\n'+''.join(internal(core/'shared'/(part+'.lsrk'))+'\n'
                                 for part in ('shapes','values'))

def replay():
    lines = (here/'scalar.txt').read_text().splitlines()
    tests = ['pub fn test_gc_looks_scalar_score() -> bool:',
             f'\tvar edits: FixedArray[u64, {len(lines)}]=fixed_new()',
             f'\tvar dst: FixedArray[u64, {6*len(lines)}]=fixed_new()']
    checks = []
    for i, line in enumerate(lines):
        edit, *expected = map(int,line.split())
        assert len(expected)==6
        tests.append(f'\tedits[{i}]={edit}')
        checks.extend(f'\tif dst[{6*i+j}]!={word}: return false' for j,word in enumerate(expected))
    tests.append(r'	if not gc_looks_scalar_history(capacity: 3, key: b"\x05\x00\x00\x00score", edits: edits.as_slice(), edit dst: dst.as_mut_slice()): return false')
    return '\n'.join(tests+checks+['\treturn true','']) + (here/'scalar_tests.lsrk').read_text()

def check(game,work,rlib,deps):
    subprocess.run(['rustc','--edition=2021',here/'scalar.rs','--extern',
        f'exact_game_core={rlib}',*deps,'-o',work/'scalar'],check=True,cwd=game,
        env=dict(os.environ,CARGO_PKG_NAME='exact-game-core'))
    raw = subprocess.check_output([work/'scalar'],text=True)
    assert raw and raw==(here/'scalar.txt').read_text()
    return len(raw.splitlines())

def extensions():
    return ''.join(internal(core/'shared'/(part+'.lsrk'))+'\n'
                   for part in ('pieces','track','pubshape'))
