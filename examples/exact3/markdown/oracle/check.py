import ctypes as c, os, struct, sys, collections, pathlib
D=pathlib.Path(os.environ["D"])
class Slice(c.Structure):
    _fields_=[("ptr",c.c_void_p),("n",c.c_uint)]
def read_row(f, raw):
    fields=[]
    for _ in range(6):
        size,=struct.unpack("<I", f.read(4))
        x=f.read(size)
        if len(x)!=size:raise ValueError("incomplete fixture")
        fields.append(x)
    return (*struct.unpack("<4I",raw),*fields)
def pairs():
    with open(D/"fixtures","rb") as f:
        while raw:=f.read(16):
            row=read_row(f,raw)
            n,=struct.unpack("<I", f.read(4))
            at=f.tell()
            alt=read_row(f,f.read(16)) if n else None
            if f.tell()-at!=n:raise ValueError("incomplete Pilot companion")
            yield row,alt
def cases():
    for row,_ in pairs():yield row
def inputs(t):
    return Slice(c.cast(c.c_char_p(t),c.c_void_p),len(t))
def main():
    k=c.CDLL(str(D/"lib.dylib")).laser_md_request
    passed=collections.Counter()
    failed=collections.Counter()
    w=[]
    for idx,row in enumerate(cases()):
        op,a,b,spoken,name,s,arg,kinds,faces,out=row
        n=8192+128*len(s)+64*(len(arg)+len(kinds)+len(faces))
        if n>len(w):w=(c.c_uint*n)()
        ret=c.c_uint(99)
        code=k(op,a,b,inputs(s),inputs(arg),inputs(kinds),inputs(faces),spoken,Slice(c.addressof(w),4*len(w)),c.byref(ret))
        actual=bytes(memoryview(w).cast("B")[4*w[2]:4*w[0]:4]) if not code and not ret.value else (code,ret.value)
        if actual==out:
            passed[op]+=1
            continue
        failed[op]+=1
        if failed[op]<=int(os.environ.get("SHOW","4")):
            pos=0
            if isinstance(actual,bytes):
                while pos<min(len(out),len(actual)) and out[pos]==actual[pos]:pos+=1
            print(idx,name,op,a,b,repr(s[:125]),"at",pos,"\nexpected",out[max(0,pos-12):pos+125],"\nactual  ",actual[max(0,pos-12):pos+125] if pos or isinstance(actual,bytes) else actual,flush=True)
    print('matched',sum(passed.values()),passed,'failed',sum(failed.values()),failed)
    if failed or not passed:sys.exit(1)
if __name__=='__main__':main()
