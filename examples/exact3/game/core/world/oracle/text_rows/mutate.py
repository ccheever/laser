"""Require a failed replay or heap assertion for each edit."""
from pathlib import Path
import os
import subprocess

source = Path('tests.lsrk').read_text()
owner = (Path(__file__).parents[2]/'text_rows.lsrk').read_text()
assert source.count(owner) == 1
edits = {
    'length': ('len>bytes.len-4:', 'len>=bytes.len-4:'),
    'utf8': ('not gd_utf8(src: value): return GcUnstaged', 'false: return GcUnstaged'),
    'finish': ('len+4!=bytes.len:', 'len+4>bytes.len:'),
    'mask': ('if cells[pos]!=0: return GcUnstaged', 'if false: return GcUnstaged'),
    'past': ('if k>=store[2]:', 'if k>store[2]:'),
    'transfer': ('heap[start+i]=value[i]', 'heap[start+i]=value[0]'),
    'live': ('cells[pos+1]=next', 'cells[pos+1]=0'),
    'skip_holes': ('if not gc_world_alive(store:, entity:): continue', 'if false: continue'),
    'reserve': ('cells[cells.len-1]=used', 'cells[cells.len-1]=0'),
    'scratch': ('scratch[used+i]=heap[start+i]', 'scratch[used+i]=heap[i]'),
    'limit': ('len>heap.len-start: return GcUnstaged', 'len>=heap.len-start: return GcUnstaged'),
    'count': ('cells[pos+2]=len', 'cells[pos+2]=0'),
    'diagnostic': ('hold UTF-8', 'hold UTF8'),
    'message': ('hold a length within the bytes', 'hold a length'),
}
for name, (old, new) in edits.items():
    assert owner.count(old) == (2 if name=='skip_holes' else 1), (name,old)
    changed = owner.replace(old, new, 1)
    Path('changed.lsrk').write_text(source.replace(owner, changed))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_strings_' in p.stdout, (name, p.stdout[-240:])
    print('rejected',name,flush=True)
