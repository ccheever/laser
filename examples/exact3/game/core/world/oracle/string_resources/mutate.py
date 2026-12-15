"""Require a failed resource assertion for each edit."""
from pathlib import Path
import os
import subprocess

source = Path('tests.lsrk').read_text()
owner = (Path(__file__).parents[2]/'string_resources.lsrk').read_text()
assert source.count(owner) == 1
edits = {
    'pinned': ('or refs>1', 'or refs>2'),
    'vacant': ('if refs==0:', 'if refs==1:'),
    'utf8': ('not gd_utf8(value)', 'false'),
    'scratch': ('size>scratch.len-end:', 'true:'),
    'fit': ('value.len>heap.len-end', 'value.len>=heap.len-end'),
    'retain': ('scratch[end+j]=heap[start+j]', 'scratch[end+j]=heap[j]'),
    'current': ('heap[end+i]=value[i]', 'heap[end+i]=value[0]'),
    'placement': ('(as_u64(end)<<32)', '(as_u64(0)<<32)'),
    'rebase': ('(as_u64(next)<<32)', '(as_u64(0)<<32)'),
    'writer': ('if s.writer!=0 or dst.len==0:', 'if dst.len==0:'),
    'short': ('size>dst.len-5', 'size>=dst.len-5'),
    'absent': ('dst[0]=0', 'dst[0]=1'),
    'length': ('as_u8(size>>(8*i))', 'as_u8(size>>(4*i))'),
    'read': ('dst[5+i]=heap[start+i]', 'dst[5+i]=heap[i]'),
    'cache': ('if plan.action==2:', 'if false:'),
    'publish': ('s.cached=true', 's.cached=false'),
    'cost': ('bytes: as_u64(size)', 'bytes: 0'),
}
for name, (old, new) in edits.items():
    assert owner.count(old)==1, (name,old)
    Path('changed.lsrk').write_text(source.replace(owner,owner.replace(old,new)))
    p = subprocess.run([os.environ['LASER'], 'test', 'changed.lsrk', '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_str_resource_' in p.stdout, (name,p.stdout[-240:])
    print('rejected',name,flush=True)
