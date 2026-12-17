#!/usr/bin/env python3
"""Self-contained native refinement, ownership and linked-evidence tests."""
import os,sys,tempfile,subprocess,struct,random,time,copy
from lang import parse,Machine,View,Error,compile_object,MASK
from evidence import verify,MachO
ROOT=os.path.dirname(os.path.abspath(__file__))
R=random.Random(192837)
def cmd(args):
    p=subprocess.run(args,capture_output=True)
    if p.returncode: raise AssertionError((args,p.stderr.decode(errors='replace')))
    return p.stdout

def oracle(n,bs,limit):
    # Independently written task reference; does not use compiler/evaluator AST.
    if n=='carry':
        d,u,inc,a=bs[:4]; size=len(d)
        if any(len(x)!=size for x in (u,inc,a)) or size%4: return 0
        c=[0]*4
        for base in range(size-4,-1,-4):
            for lane in range(4):
                i=base+lane; a[i]=c[lane]&(~d[i]&MASK); c[lane]=a[i]|u[i]; inc[i]=c[lane]
        return 1
    if n=='unfold':
        d=bs[0]
        for i in range(1,len(d)):
            if d[i]==0: return 0
            d[i]^=d[i-1]
        return 1
    if n=='compose':
        if not bs[0]: return 2
        if not oracle('carry',[bs[0][:-1],bs[0][1:],bs[1],bs[2]],0): return 2
        return oracle('unfold',[bs[1]],0)
    g,e,d,u,inc,a=bs; size=len(g)
    if size%4 or len(e)%2 or limit==MASK or any(len(x)!=size for x in (d,u,inc,a)) or any(inc) or any(a): return MASK
    def target(t): return t%4==0 and t<size
    endpoint=0
    for i in range(0,size,4):
        x,y,start,stop=g[i:i+4]
        if any(t!=0xffffffff and not target(t) for t in (x,y)): return MASK
        if start!=endpoint or stop<start or stop>len(e) or stop%2: return MASK
        endpoint=stop
    if endpoint!=len(e) or any(not target(t) for t in e[::2]): return MASK
    for p in range(1,limit+1):
        changed=False
        for i in range(size-4,-1,-4):
            v=[0]*4
            for lane in range(4):
                for succ in g[i:i+2]:
                    if succ!=0xffffffff: v[lane]|=inc[succ+lane]
                v[lane]&=~d[i+lane]&MASK
                for z in range(g[i+2],g[i+3],2):
                    bits=inc[e[z]+lane]; reg=e[z+1]
                    if reg<256 and reg//64==lane: bits&=~(1<<(reg%64))&MASK
                    v[lane]|=bits
            for lane in range(4):
                j=i+lane; new=v[lane]|u[j]
                changed|=a[j]!=v[lane] or inc[j]!=new; a[j]=v[lane]; inc[j]=new
        if not changed: return p
    return 0

def run():
    source=open(os.path.join(ROOT,'public.src')).read(); fs=parse(source); cases=[]
    def add(n,bs,lim=0): cases.append((n,bs+[[] for _ in range(6-len(bs))],lim))
    def words(n): return [R.getrandbits(64) for _ in range(n)]
    for n in range(25):
        for _ in range(3):
            add('carry',[words(n),words(n),words(n),words(n)])
            add('unfold',[words(n)])
            arr=words(n)
            if n>1: arr[R.randrange(1,n)]=0
            add('unfold',[arr])
            add('compose',[words(n+1),words(n),words(n)])
    for _ in range(30):
        ns=[R.randrange(10) for _ in range(4)]; add('carry',[words(n) for n in ns])
        add('compose',[words(ns[0]),words(ns[1]),words(ns[2])])
    for rows in range(8):
        for _ in range(12):
            g=[]; e=[]; n=rows*4
            for i in range(rows):
                start=len(e)
                for z in range(R.randrange(4)): e.extend([4*R.randrange(rows),R.randrange(320)])
                targets=[0xffffffff]+list(range(0,n,4))
                g.extend([R.choice(targets),R.choice(targets),start,len(e)])
            d=words(n); u=words(n)
            for lim in (0,1,2,8): add('solve',[g[:],e[:],d[:],u[:],[0]*n,[0]*n],lim)
            # Adversarial geometry and initialized output errors.
            if n:
                bad=g[:]; bad[0]=1; add('solve',[bad,e[:],d[:],u[:],[0]*n,[0]*n],4)
                bad=g[:]; bad[2]=2; add('solve',[bad,e[:],d[:],u[:],[0]*n,[0]*n],4)
                dirty=[0]*n; dirty[-1]=1; add('solve',[g[:],e[:],d[:],u[:],dirty,[0]*n],4)
            add('solve',[g[:],e[:],d[:],u[:],[0]*n,[0]*n],MASK)
    add('solve',[[],[0,0],[],[],[],[]],1)
    with tempfile.TemporaryDirectory(prefix='rill-test-') as td:
        obj=os.path.join(td,'p.o'); exe=os.path.join(td,'native'); packet=os.path.join(td,'input')
        t=time.perf_counter(); compiled=compile_object(source,obj); buildtime=time.perf_counter()-t
        cmd(['clang','-O2',os.path.join(ROOT,'driver.c'),obj,'-o',exe])
        t=time.perf_counter(); verify(source,exe); checktime=time.perf_counter()-t
        def native(n,bs,lim):
            payload=struct.pack('<Q6I',lim,*map(len,bs))
            for j,b in enumerate(bs): payload+=struct.pack('<'+('I' if n=='solve' and j<2 else 'Q')*len(b),*b)
            open(packet,'wb').write(payload); raw=cmd([exe,n,packet]); r=struct.unpack_from('<Q',raw)[0]; off=8; out=[]
            for j,b in enumerate(bs):
                w=4 if n=='solve' and j<2 else 8; out.append(list(struct.unpack_from('<'+('I' if w==4 else 'Q')*len(b),raw,off))); off+=w*len(b)
            assert off==len(raw); return r,out
        for index,(n,bs,lim) in enumerate(cases):
            ob=copy.deepcopy(bs); want=oracle(n,ob,lim)
            sb=copy.deepcopy(bs); args=[View(b) for b in sb[:len(fs[n]['args'])-(n=='solve')]]
            if n=='solve': args.append(lim)
            sr=Machine(fs).run(n,args)
            assert (sr,sb)==(want,ob),('spec/reference',index,n,sr,want)
            got=native(n,bs,lim)
            assert got==(want,ob),('native/reference',index,n,got,(want,ob))
        # Same specification, replace pinned lowering by stack lowering.
        stack=source.replace('refine unfold using register { pin prev = x9; encode xor = 0xca0b014a; }','refine unfold using stack { }')
        obj2=os.path.join(td,'stack.o'); exe2=os.path.join(td,'stack'); compile_object(stack,obj2); cmd(['clang','-O2',os.path.join(ROOT,'driver.c'),obj2,'-o',exe2]); verify(stack,exe2)
        old=exe; exe=exe2
        for n,bs,lim in cases:
            if n not in ('unfold','compose'): continue
            ob=copy.deepcopy(bs); want=oracle(n,ob,lim); assert native(n,bs,lim)==(want,ob)
        exe=old
        # Validate the real storage refinement against a deliberately wrong MOV.
        from refinement import validate
        om=MachO(obj); oa,oc=om.region('_unfold','_rill_end_unfold'); osct=om.symbols['_unfold'][1]
        oi=next(i for i in range(0,len(oc),4) if struct.unpack_from('<I',oc,i)[0]==0xaa0a03e9)
        od=bytearray(open(obj,'rb').read()); struct.pack_into('<I',od,osct['off']+oa-osct['addr']+oi,0xaa0a03e8)
        badobj=os.path.join(td,'wrong-register.o'); open(badobj,'wb').write(od)
        try: validate(compiled,badobj); raise AssertionError('wrong storage refinement accepted')
        except Error: pass
        # Mutation tests: never execute these files.
        m=MachO(exe); base,code=m.region('_unfold','_rill_end_unfold'); sec=m.symbols['_unfold'][1]; off=sec['off']+base-sec['addr']
        data=bytearray(open(exe,'rb').read()); data[off+12]^=1; corrupt=os.path.join(td,'corrupt'); open(corrupt,'wb').write(data)
        try: verify(source,corrupt); raise AssertionError('corruption accepted')
        except Error: pass
        try: verify(source+'\n// changed\n',exe); raise AssertionError('stale source accepted')
        except Error: pass
        # Change a real BL to a wrong checked destination.
        m=MachO(exe); at,code=m.region('_compose','_rill_end_compose'); sec=m.symbols['_compose'][1]
        offset=next(i for i in range(0,len(code),4) if struct.unpack_from('<I',code,i)[0]&0xfc000000==0x94000000)
        word=0x94000000|(((m.symbols['_unfold'][0]-(at+offset))//4)&0x3ffffff)
        data=bytearray(open(exe,'rb').read()); struct.pack_into('<I',data,sec['off']+at-sec['addr']+offset,word); open(corrupt,'wb').write(data)
        try: verify(source,corrupt); raise AssertionError('wrong call accepted')
        except Error: pass
        negatives=[open(os.path.join(ROOT,'bad.src')).read(),source.replace('pin prev = x9','pin prev = x19'),source.replace('0xca0b014a','0xcb0b014a'),'spec x() fails 0 { return mystery(1); }','spec x() fails 0 { return x(); }','spec x(a: read64) fails 0 { a[0]=1; return 0; }','spec x() fails 0 { return missing; }','spec t(a: read32, b: read64, flag: u64) fails 0 { if flag { view v = a[0:1]; let x = v[0]; } else { view v = b[0:1]; let y = v[0]; } return 1; }']
        for s in negatives:
            try: parse(s); raise AssertionError('invalid program accepted')
            except Error: pass
        rejected=os.path.join(td,'rejected.o')
        refusal=subprocess.run([sys.executable,'-B',os.path.join(ROOT,'build.py'),os.path.join(ROOT,'bad.src'),rejected],capture_output=True,text=True)
        assert refusal.returncode and not os.path.exists(rejected) and 'conflicting edit' in refusal.stderr
        exsource=open(os.path.join(ROOT,'examples.src')).read(); exobj=os.path.join(td,'examples.o'); exexe=os.path.join(td,'examples')
        compile_object(exsource,exobj); cmd(['clang','-O2',os.path.join(ROOT,'examples.c'),exobj,'-o',exexe]); verify(exsource,exexe); print(cmd([exexe]).decode().strip())
        print('PASS %d native cases + %d replacement cases; independent oracle and executable spec agree.'%(len(cases),sum(n in ('unfold','compose') for n,_,_ in cases)))
        print('PASS 8 static refusals, wrong storage refinement, corrupt instruction, wrong BL destination, stale source. Corrupt files were not executed.')
        print('build %.4fs; linked check %.4fs; object %d bytes; linked %d bytes'%(buildtime,checktime,os.path.getsize(obj),os.path.getsize(exe)))
        print('code bytes',verify(source,exe)[1])
if __name__=='__main__': run()
