"""Compare caller-owned column prefixes to the recorded exact-route results."""
from pathlib import Path
import collections, ctypes as ct, gzip, json, os

class Loan(ct.Structure):
    _fields_=[("ptr",ct.c_void_p),("length",ct.c_uint32)]

s=Path(os.environ["S"])
project=ct.CDLL(str(s/"columns.so")).laser_route_project_columns
project.argtypes=[Loan,Loan,Loan,ct.POINTER(ct.c_uint32)]
h=(ct.c_uint32*(1<<21))()
dst=(ct.c_uint32*13)()
sentinel=0xdeadbeef
def call(src,capacity,expected,room=len(h)):
    buf=ct.create_string_buffer(src)
    dst[:]=[sentinel]*len(dst)
    n=ct.c_uint32()
    status=project(Loan(ct.addressof(buf),len(src)),Loan(ct.addressof(dst),capacity),
                   Loan(ct.addressof(h),room),ct.byref(n))
    want=0xffffffff if expected is None else len(expected)//4
    words=expected or []
    assert status==0 and n.value==want and dst[:]==words+[sentinel]*(len(dst)-len(words)),(
        src[:240],capacity,room,status,n.value,dst[:],expected)

counts=collections.Counter()
short=0
for line in gzip.open("oracle/vectors.jsonl.gz"):
    request,expected=json.loads(line)
    op=json.loads(request)["op"]
    if op not in ("rects","project","layout"):
        continue
    result=json.loads(expected)
    rows=result if op=="rects" else result[1]
    words=[int(x) for row in rows for x in row]
    call(request.encode(),len(words),words)
    if words:
        call(request.encode(),len(words)-1,None)
        short+=1
    counts[op]+=1
assert counts=={"rects":110,"project":223,"layout":3} and short==314,counts
for bad in (b"null",b"[",b"{}",b'{"op":"names"}',b'{"op":"run"}',
            b'{"op":"project","checked":true,"table":{"routes":[]}}'):
    call(bad,12,None)
for size in (0,15,16,30,80):
    call(b'{"op":"rects","specs":[1,null]}',12,None,size)
print(sum(counts.values()),"Rust column vectors,",short,"short destinations and 11 refusals passed")
