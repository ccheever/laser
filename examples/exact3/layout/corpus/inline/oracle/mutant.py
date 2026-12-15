"""Fast independent native replay of all public generation paths for kmutate."""
import ctypes as c
import json
import lzma
import os
from pathlib import Path
import resource
import subprocess
import sys
import tempfile

resource.setrlimit(resource.RLIMIT_CPU,(20,21))
source='\n'.join(Path(p).read_text() for p in Path('join.txt').read_text().split('vendor/base/digest.lsrk')[0].splitlines())
if len(sys.argv)>1 and sys.argv[1]=='tree':
    source+='\n'+Path('tree.lsrk').read_text()
source+='\n'+Path('oracle/replay.lsrk').read_text().replace('pub fn test_lc_inline_span','@export_abi\npub fn test_lc_inline_span')
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as root:
    path=Path(root)/'mutated.lsrk'
    path.write_text(source)
    lib=Path(root)/'libcases.a'
    shared=Path(root)/'cases.so'
    subprocess.run([os.environ['LASER'],'build',path,'--release','--lean','--static-lib',lib],check=True)
    opts=['-dynamiclib','-Wl,-force_load,'+str(lib)] if sys.platform=='darwin' else [
          '-shared','-Wl,--whole-archive',lib,'-Wl,--no-whole-archive']
    subprocess.run(['clang',*opts,'-o',shared],check=True)
    api=c.CDLL(str(shared))
    ok=c.c_uint8()
    assert api.laser_test_lc_inline_span(c.byref(ok))==0 and ok.value==1
    class Slice(c.Structure):
        _fields_=[('ptr',c.POINTER(c.c_int32)),('len',c.c_uint32)]
    words=(c.c_int32*512)()
    ret=c.c_int32()
    def call(group,i,n):
        words[0]=-42
        assert api.laser_lc_inline_case(group,i,Slice(words,n),c.byref(ret))==0
        if ret.value<=0: assert words[0]==-42
        return ret.value
    ends={}
    for line in lzma.open('oracle/cases.jsonl.xz'):
        group,i,tape=json.loads(line)
        for g,j in [(group,i)]+([(15,i-87)] if group==2 and i>=87 else []):
            n=len(tape)
            assert call(g,j,n-1)==-1
            assert call(g,j,n)==n and list(words[:n])==tape,(g,j)
            ends[g]=j+1
    for g,i in ends.items():
        assert call(g,i,512)==0 and call(g,0xffffffff,512)==0
    assert call(0xffffffff,0,512)==0
    if len(sys.argv)>1 and sys.argv[1]=='tree':
        class Bytes(c.Structure):
            _fields_=[('ptr',c.POINTER(c.c_uint8)),('len',c.c_uint32)]
        for line in lzma.open('oracle/columns.jsonl.xz'):
            g,j,answer=json.loads(line)
            ns,nc,np,_,nt=answer[:5]
            buf=[(c.c_int32*n)() for n in (11*ns,nc,6*np,5,3)]
            text=(c.c_uint8*nt)()
            args=[Slice(a,len(a)) for a in buf]
            args.insert(3,Bytes(text,nt))
            assert api.laser_lc_inline_tree(g,j,*args,c.byref(ret))==0 and ret.value==1
            assert [w & 0xffffffff for i in (3,4,0,1,2) for w in buf[i]]+list(text)==answer
            if g==j==0:
                for arg in args:
                    arg.len-=1
                    assert api.laser_lc_inline_tree(g,j,*args,c.byref(ret))==0 and ret.value==-1
                    arg.len+=1
