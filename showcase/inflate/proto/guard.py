"""Exact beginning/end guard pages for input and output (candidate only).

State/canary/unused-content tests are in differential.py. This process will fault
on any candidate read/write beyond its declared source/output range.
"""
import ctypes as c
import json
import mmap
from pathlib import Path
from differential import Candidate,State,HERE,EXT,BUILD
from cases import directed
libc = c.CDLL(None)
libc.mmap.argtypes = [c.c_void_p,c.c_size_t,c.c_int,c.c_int,c.c_int,c.c_long]
libc.mmap.restype = c.c_void_p
libc.mprotect.argtypes = [c.c_void_p,c.c_size_t,c.c_int]
libc.munmap.argtypes = [c.c_void_p,c.c_size_t]
PAGE = mmap.PAGESIZE
class Guard:
    def __init__(self,n,end):
        size = max(PAGE,((n+PAGE-1)//PAGE)*PAGE)
        self.size = size+2*PAGE
        self.base = libc.mmap(None,self.size,3,0x1002,-1,0)
        assert self.base not in [None,c.c_void_p(-1).value]
        assert libc.mprotect(self.base,PAGE,0) == 0
        assert libc.mprotect(self.base+PAGE+size,PAGE,0) == 0
        self.ptr = self.base+PAGE+(size-n if end else 0)
    def close(self):
        assert libc.munmap(self.base,self.size) == 0

def main():
    candidate = Candidate(BUILD/'proto.dylib')
    scratch = (c.c_uint32*2048)()
    rows = [json.loads(l) for l in (HERE.parent/'gateway-bench/recorded/corpus.jsonl').read_text().splitlines()]
    count = 0
    for end in [False,True]:
        for connection in sorted({r['connection'] for r in rows}):
            state = State(); candidate.lib.laser_gateway_reset(c.byref(state))
            for row in [r for r in rows if r['connection'] == connection]:
                wire = (EXT/row['wire']).read_bytes(); plain = (EXT/row['plain']).read_bytes()
                source,output = Guard(len(wire),end),Guard(len(plain),end)
                c.memmove(source.ptr,wire,len(wire))
                made = candidate.lib.laser_gateway_message(c.byref(state),source.ptr,len(wire),output.ptr,len(plain),scratch,8192)
                assert made == len(plain) and c.string_at(output.ptr,made) == plain,row['id']
                source.close(); output.close(); count += 1
        for cls,wire,cap in directed():
            source,output = Guard(len(wire),end),Guard(cap,end)
            c.memmove(source.ptr,wire,len(wire))
            state = State(); candidate.lib.laser_gateway_reset(c.byref(state))
            candidate.lib.laser_gateway_message(c.byref(state),source.ptr,len(wire),output.ptr,cap,scratch,8192)
            source.close(); output.close(); count += 1
    receipt = {'guard_calls':count,'frozen_guard_calls':204,'endpoints':['exact-start','exact-end'],'faults':0}
    (HERE/'recorded/guards.json').write_text(json.dumps(receipt,indent=2)+'\n')
    print(receipt)

if __name__ == '__main__':
    main()
