"""Refuse edits only through the transaction assertions."""
from pathlib import Path
import os
import subprocess

source = Path('tests.lsrk').read_text()
edits = {
    'size': ('1+6*as_u64(slots)', '1+5*as_u64(slots)'),
    'occupancy': ('if cells[at]!=0: return GcUnstaged', 'if false: return GcUnstaged'),
    'bool': ('width==1 and bytes[0]>1', 'width==1 and bytes[0]>2'),
    'bound': ('if bytes.len<width:', 'if bytes.len<=width:'),
    'extra': ('if bytes.len>width:', 'if bytes.len>width+1:'),
    'column': ('slot=gc_staging_column(saved:, id: column)', 'slot=gc_staging_column(saved:, id: 0)'),
    'high': ('hi=bytes.read_u32_le(4)', 'hi=bytes.read_u32_le(0)'),
    'word': ('cells[at+1]=lo', 'cells[at+1]=hi'),
    'generation': ('cells[row]=entity.generation', 'cells[row]=0'),
    'absent': ('cells[dst]=width', 'cells[dst]=1'),
    'clear': ('cells[src]=0', 'cells[src]=1'),
    'stale': ('if cells[row]!=entity.generation:', 'if false:'),
    'diagnostic': ('a row staged once', 'a row staged twice'),
    'ordinal': ('stage one of its own', 'stage another one'),
    'offset': ('the bytes end at offset', 'the bytes end past offset'),
    'end': ('the end of the value', 'the end of this value'),
}
for name, (old, new) in edits.items():
    assert source.count(old) == 1, (name,old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_fixed_' in p.stdout, (name, p.stdout[-240:])
    print('rejected',name,flush=True)
