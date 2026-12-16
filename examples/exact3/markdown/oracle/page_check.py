"""Replay staged requests with a single loan, including directory misses."""
import ctypes as c
import gzip
from pathlib import Path
import os,signal,struct,subprocess,sys,tempfile
from pages import joined

class Slice(c.Structure):
    _fields_=[('p',c.c_void_p),('n',c.c_uint)]

def policy(k):
    """Boundary pairs for every host loan transition and field tag."""
    u,r=c.c_uint64,c.c_uint32
    def scalar(name,*types):
        fn=getattr(k,'laser_pg_'+name)
        fn.argtypes=[*types,c.POINTER(r)]
        def call(*args):
            out=r(99)
            if fn(*args,c.byref(out)):raise ValueError(name,args)
            return out.value
        return call
    def same(a,b):
        if a!=b:raise ValueError(a,b)
    maximum=2**32-1
    initial=scalar('initial',u,u,u,u,r)
    for i in range(4):
        args=[0]*4
        for n,w in [(maximum,12288),(maximum+1,0)]:
            args[i]=n
            same(initial(*args,maximum),w)
    for n in [0,85,86]:
        same(initial(n,0,0,0,maximum),4096+min(8192,96*n))
    for n in [1,127,128,129]:
        for j in range(3):
            other=[0]*3
            other[j]=n
            same(initial(0,*other,maximum),4096+min(8192,64*n))
    grow=scalar('grow',r,r)
    retry=scalar('retry',r,r)
    for n,m,w in [(1,0,2),(10,19,20),(10,20,20),(10,21,21),(maximum,0,0),(2**31,0,maximum),(2**31-1,0,maximum-1)]:
        same(grow(n,m),w)
    for n,m,w in [(1,0,0),(1,1,2),(1,400000000,400000000),(1,400000001,0)]:
        same(retry(n,m),w)
    plan=scalar('plan',r,r,r,r,u,u,u,u,r,u,u,Slice)
    body=(u*9)()
    def check(kind,words,n=0,arg=0,kinds=0,faces=0,old=0,minimum=0,op=3,mode=0,stride=1024):
        got=plan(op,5,7,mode,n,arg,kinds,faces,stride,old,minimum,Slice(c.addressof(body),9))
        same(got,kind)
        split=max(n,arg,kinds,faces)>stride
        whole=op==3 and mode&4!=0 and kind>=3
        same(list(body),[words,5+(7<<32 if split and op in (5,6) else 0),2**64-1 if whole else 7,
                         mode&3,128,137+n,137+n+arg,137+n+arg+kinds,int(not whole)])
    check(1,8192)
    check(2,8272,1)
    check(2,90112,1024)
    check(3,90192,1025)
    for op in range(2,8):
        for mode in [0,2,4,6]:
            check(3,90192,1025,op=op,mode=mode)
            check(4,1024,1537,op=op,mode=mode)
    check(3,131072,1536)
    check(4,1024,1537)
    check(1,8192,old=4096)
    check(2,8193,old=4096,minimum=8193)
    check(2,131072,old=65537)
    check(2,131072,old=131071)
    check(4,1024,old=131072)
    check(4,1048576,old=128*maximum,stride=maximum)
    check(4,1048576,n=128*maximum+1,stride=maximum)
    for label in ['arg','kinds','faces']:
        for n in [1024,1025,1920,1921,131072,131073]:
            kind=2 if n<=1024 else 3 if n<=1920 else 4
            check(kind,1024 if kind==4 else 8192+64*n,**{label:n})
    number=scalar('number',u,r,Slice)
    schema=scalar('schema',r,r,r,r,Slice)
    buf=c.create_string_buffer(32)
    dst=lambda n:Slice(c.addressof(buf),n)
    same(number(0,0,dst(20)),0)
    for value in [0,1,9,10,11,109,1000,maximum,maximum+1,2**64-1]:
        for colon in [0,1]:
            length=number(value,colon,dst(21))
            same(buf.raw[:length],(str(value)+':'*colon).encode())
    same(schema(0,0,0,0,dst(31)),0)
    for first in [0,1]:
        for form in [1,2,3]:
            for role in [0,1]:
                sep=b'' if first else b','
                fields=[b'[',sep+b'{"name":',[b',"scheme":',b',"link":"relative"',b',"prefix":'][form-1],
                        [b',"role":"button"}',b',"role":"link"}'][role],sep+b'{"source":',b',"label":',b',"icon":',
                        b',"title":',b',"color":',b',"backgroundColor":',b',"direction":',b',"ariaLabel":',b'}',b']']
                for f,want in enumerate(fields):
                    length=schema(f,form,role,first,dst(32))
                    same(buf.raw[:length],want)

def replay(lib,quick=False):
    k=c.CDLL(str(lib))
    policy(k)
    u=c.c_uint64
    r=c.c_uint32
    k.laser_pg_words.argtypes=[c.POINTER(r)]
    k.laser_pg_begin.argtypes=[u]*9+[Slice,c.POINTER(r)]
    k.laser_pg_step.argtypes=[Slice,Slice,c.POINTER(r)]
    n=r()
    if k.laser_pg_words(c.byref(n)) or not 144<n.value<8192:raise ValueError('bad state size')
    state=(u*n.value)()
    st=Slice(c.addressof(state),len(state))
    ret=r(9)
    tiny=(u*1)()
    short=Slice(c.addressof(tiny),1)
    if k.laser_pg_begin(*[0]*9,short,c.byref(ret)) or ret.value!=2:raise ValueError('short begin')
    for x,y in [(short,short),(st,Slice())]:
        if k.laser_pg_step(x,y,c.byref(ret)) or ret.value!=2:raise ValueError('short page')
    def case(op,a,b,mode,s,arg,kinds,faces,answer,width):
        pages={}
        def get(index):
            if index not in pages:pages[index]=(u*width)()
            return pages[index]
        start=128
        for i,field in enumerate((s,arg,kinds,faces)):
            j=0
            while j<len(field):
                p,t=divmod(start+j,width)
                size=min(width-t,len(field)-j)
                memoryview(get(p)).cast('B')[8*t:8*(t+size):8]=field[j:j+size]
                j+=size
            start+=len(field)+(9 if i==0 else 0)
        rc=k.laser_pg_begin(op,a,b,len(s),s.count(b'\n'),len(arg),len(kinds),len(faces),mode,st,c.byref(ret))
        if rc or ret.value:raise ValueError('entry',op,rc,ret.value)
        visits=0
        while True:
            page=get(state[131])
            rc=k.laser_pg_step(st,Slice(c.addressof(page),width),c.byref(ret))
            if rc or ret.value!=1:break
            visits+=1
            if visits>200000:raise ValueError('no progress',op,s[:35],list(state[128:133]))
        if rc or ret.value or state[132] or not state[2]<=state[0]:
            raise ValueError('status',count,op,s[:45],arg[:45],rc,ret.value,list(state[128:133]))
        if op in (5,6):answer=answer.replace(b'4294967295:',b'18446744073709551615:')
        if state[0]-state[2]>len(answer)+4096:raise ValueError('overrun',count,op)
        got=bytes(get(i//width)[i%width] for i in range(state[2],state[0]))
        if got!=answer:raise ValueError('output',count,op,s[:60],arg[:45],got[:140],answer[:140])
        return visits,len(pages)

    count=pos=crossings=0
    data=gzip.decompress(Path('oracle/vectors.bin.gz').read_bytes())
    signal.alarm(20 if quick else 300)
    while pos<len(data):
        op,a,b,mode,*sizes=struct.unpack_from('<9I',data,pos)
        pos+=36
        args=[]
        for size in sizes:
            args.append(data[pos:pos+size])
            pos+=size
        if op==0:continue
        width=65536
        if count<64 and sum(sizes)<256:width=17
        visits,banks=case(op,a,b,mode,*args,width)
        crossings+=visits
        count+=1
        if quick and count>=512:break
    signal.alarm(0)
    if not count or crossings<128:raise ValueError('missing page faults')
    print(f'matched {count} staged calls with {crossings} page changes',flush=True)

def build(root):
    src=root/'pg.lsrk'
    src.write_text(joined())
    subprocess.run([os.environ['LASER'],'build',src,'--target=native64','--release','--lean','--emit-abi',root],stdout=subprocess.DEVNULL,check=True)
    subprocess.run(['clang','-shared','-fPIC',root/'pg.c','-O3','-ffp-contract=off','-o',root/'libpg.so'],check=True)

if __name__=='__main__':
    if len(sys.argv)>1:
        with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
            build(Path(d))
            replay(Path(d)/'libpg.so',sys.argv[1]=='fast')
    else:replay(Path(os.environ['D'])/'k/libpg.so')
