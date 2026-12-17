"""Rill: executable specifications, interpreter, ownership checker, ARM64 refinement."""
import re, hashlib, struct, subprocess, tempfile, os
MASK=(1<<64)-1
class Error(Exception): pass

def tokens(s):
    pat=r'\s+|//[^\n]*|0x[0-9a-fA-F]+|[0-9]+|[A-Za-z_][A-Za-z_0-9]*|==|!=|<=|>=|<<|>>|&&|\|\||->|.'
    out=[]
    for m in re.finditer(pat,s):
        t=m.group()
        if not t.isspace() and not t.startswith('//'): out.append((t,s.count('\n',0,m.start())+1))
    return out+[('<eof>',s.count('\n')+1)]
class Parser:
    def __init__(self,s): self.ts=tokens(s); self.i=0
    def peek(self): return self.ts[self.i][0]
    def pop(self): t=self.peek(); self.i+=1; return t
    def need(self,t):
        if self.pop()!=t: self.err('expected '+t)
    def err(self,s): raise Error('line %d: %s (near %s)'%(self.ts[max(0,self.i-1)][1],s,self.ts[max(0,self.i-1)][0]))
    def name(self):
        t=self.pop()
        if not re.fullmatch('[A-Za-z_][A-Za-z_0-9]*',t): self.err('expected name')
        return t
    def parse(self):
        fs={}; refs={}
        while self.peek()!='<eof>':
            tag=self.pop(); n=self.name()
            if tag=='refine':
                self.need('using'); mode=self.pop(); pins={}; encodings={}
                if mode not in ('stack','register'): self.err('unknown refinement strategy')
                self.need('{')
                while self.peek()!='}':
                    control=self.pop(); v=self.name(); self.need('=')
                    if control=='pin':
                        r=self.name()
                        if v in pins: self.err('duplicate pin')
                        pins[v]=r
                    elif control=='encode':
                        e=self.expr()
                        if e[0]!='num': self.err('encoding requires literal')
                        if v in encodings: self.err('duplicate encoding')
                        encodings[v]=e[1]
                    else: self.err('unsupported refinement demand '+control)
                    self.need(';')
                self.need('}')
                if n in refs: self.err('duplicate refinement')
                refs[n]=(mode,pins,encodings); continue
            if tag!='spec': self.err('expected spec or refine')
            self.need('('); args=[]
            while self.peek()!=')':
                a=self.name(); self.need(':'); typ=self.name()
                if typ not in ('u64','read64','read32','edit64','edit32'): self.err('unknown type '+typ)
                args.append((a,typ))
                if self.peek()!=',': break
                self.pop()
            self.need(')'); self.need('fails'); fail=self.expr(); body=self.block()
            if n in fs: self.err('duplicate specification')
            fs[n]={'name':n,'args':args,'fail':fail,'body':body,'pins':{},'encodings':{},'mode':'stack'}
        for n,(mode,pins,encodings) in refs.items():
            if n not in fs: raise Error('refinement of unknown specification '+n)
            fs[n]['mode']=mode; fs[n]['pins']=pins; fs[n]['encodings']=encodings
        for f in fs.values(): Checker(fs,f).check()
        visiting=set(); done=set()
        def visit(n):
            if n in visiting: raise Error('recursive call cycle: '+n)
            if n in done: return
            visiting.add(n)
            for c in fs[n]['calls']: visit(c)
            visiting.remove(n); done.add(n)
        for n in fs: visit(n)
        return fs
    def block(self):
        self.need('{'); out=[]
        while self.peek()!='}':
            if self.peek()=='<eof>': self.err('unterminated block')
            out.append(self.stmt())
        self.need('}'); return out
    def stmt(self):
        t=self.pop()
        if t=='let':
            n=self.name(); self.need('='); e=self.expr(); self.need(';'); return ('let',n,e)
        if t=='view':
            n=self.name(); self.need('='); b=self.name(); self.need('['); lo=self.expr(); self.need(':'); hi=self.expr(); self.need(']'); self.need(';'); return ('view',n,b,lo,hi)
        if t=='split':
            b=self.name(); self.need('at'); at=self.expr(); self.need('into'); a=self.name(); self.need(','); c=self.name(); self.need(';'); return ('split',b,at,a,c)
        if t in ('if','while'):
            e=self.expr(); body=self.block(); alt=[]
            if t=='if' and self.peek()=='else': self.pop(); alt=self.block()
            return (t,e,body,alt)
        if t=='return': e=self.expr(); self.need(';'); return ('return',e)
        if not re.fullmatch('[A-Za-z_][A-Za-z_0-9]*',t): self.err('unknown statement '+t)
        if self.peek()=='[':
            self.pop(); i=self.expr(); self.need(']'); self.need('='); e=self.expr(); self.need(';'); return ('store',t,i,e)
        self.need('='); e=self.expr(); self.need(';'); return ('set',t,e)
    PREC={'||':1,'&&':2,'|':3,'^':4,'&':5,'==':6,'!=':6,'<':7,'>':7,'<=':7,'>=':7,'<<':8,'>>':8,'+':9,'-':9,'*':10}
    def expr(self,p=0):
        t=self.pop()
        if t in ('~','!','-'): left=('un',t,self.expr(11))
        elif t=='(': left=self.expr(); self.need(')')
        elif re.fullmatch('0x[0-9a-fA-F]+|[0-9]+',t):
            v=int(t,0) if t.startswith('0x') else int(t)
            if v>MASK: self.err('integer outside u64')
            left=('num',v)
        elif re.fullmatch('[A-Za-z_][A-Za-z_0-9]*',t):
            if self.peek()=='(':
                self.pop(); es=[]
                while self.peek()!=')':
                    es.append(self.expr())
                    if self.peek()!=',': break
                    self.pop()
                self.need(')'); left=('call',t,es)
            elif self.peek()=='[':
                self.pop(); e=self.expr(); self.need(']'); left=('load',t,e)
            else: left=('var',t)
        else: self.err('invalid expression')
        while self.peek() in self.PREC and self.PREC[self.peek()]>=p:
            op=self.pop(); right=self.expr(self.PREC[op]+1); left=('bin',op,left,right)
        return left
ENCODINGS={'add':(0x8b0b014a,0xab0b014a),'sub':(0xcb0b014a,0xeb0b014a),'xor':(0xca0b014a,), 'and':(0x8a0b014a,), 'or':(0xaa0b014a,)}
class Checker:
    def __init__(self,fs,f): self.fs=fs; self.f=f; self.env={}; self.calls=set(); self.retired=set(); self.storage={}
    def add(self,n,t,root=None,path=()):
        if n in self.env: raise Error('duplicate local '+n)
        if n in self.storage and self.storage[n]!=t: raise Error('local name reused with a different storage type: '+n)
        self.storage[n]=t
        self.env[n]=(t,root,path)
    def scalar(self,e):
        if self.expr(e)!='u64': raise Error('expected scalar expression')
    def buf(self,n):
        if n not in self.env or self.env[n][0]=='u64': raise Error('unknown buffer '+n)
        if n in self.retired: raise Error('access to suspended split parent '+n)
        return self.env[n]
    def expr(self,e):
        k=e[0]
        if k=='num': return 'u64'
        if k=='var':
            if e[1] not in self.env: raise Error('unknown variable '+e[1])
            if self.env[e[1]][0]!='u64': self.buf(e[1])
            return self.env[e[1]][0]
        if k=='load': self.buf(e[1]); self.scalar(e[2]); return 'u64'
        if k=='un': self.scalar(e[2]); return 'u64'
        if k=='bin': self.scalar(e[2]); self.scalar(e[3]); return 'u64'
        if k=='call':
            n,args=e[1:]
            if n=='len':
                if len(args)!=1 or args[0][0]!='var': raise Error('len needs a buffer')
                self.buf(args[0][1]); return 'u64'
            if n not in self.fs: raise Error('unknown operation '+n)
            want=self.fs[n]['args']
            if sum(1 if t=='u64' else 2 for _,t in want)>16: raise Error('call exceeds 16 ABI words')
            if len(args)!=len(want): raise Error('arity mismatch calling '+n)
            borrows=[]
            for a,(_,t) in zip(args,want):
                if t=='u64': self.scalar(a); continue
                if a[0]!='var': raise Error('buffer arguments must name checked views')
                got,root,path=self.buf(a[1])
                if got[-2:]!=t[-2:] or (t.startswith('edit') and not got.startswith('edit')): raise Error('buffer type mismatch calling '+n)
                for rt,pp,edit in borrows:
                    disjoint=any(x!=y for x,y in zip(path,pp))
                    if root==rt and not disjoint and (edit or t.startswith('edit')): raise Error('conflicting edit borrows in call to '+n)
                borrows.append((root,path,t.startswith('edit')))
            self.calls.add(n); return 'u64'
        raise Error('unknown expression')
    def block(self,ss):
        for s in ss:
            k=s[0]
            if k=='let': self.scalar(s[2]); self.add(s[1],'u64')
            elif k=='set':
                if s[1] not in self.env or self.env[s[1]][0]!='u64': raise Error('assignment to unknown scalar '+s[1])
                self.scalar(s[2])
            elif k=='store':
                if not self.buf(s[1])[0].startswith('edit'): raise Error('write through read buffer '+s[1])
                self.scalar(s[2]); self.scalar(s[3])
            elif k=='view':
                t,r,p=self.buf(s[2]); self.scalar(s[3]); self.scalar(s[4])
                if t.startswith('edit'): raise Error('editable subdivision requires split')
                self.add(s[1],t,r,p)
            elif k=='split':
                t,r,p=self.buf(s[1]); self.scalar(s[2]); self.retired.add(s[1]); self.add(s[3],t,r,p+(0,)); self.add(s[4],t,r,p+(1,))
            elif k in ('if','while'):
                self.scalar(s[1]); env=dict(self.env); retired=set(self.retired)
                self.block(s[2]); self.env=dict(env); self.retired=set(retired)
                self.block(s[3]); self.env=env; self.retired=retired
            elif k=='return': self.scalar(s[1])
            else: raise Error('unknown statement')
    def check(self):
        for n,t in self.f['args']: self.add(n,t,n)
        self.scalar(self.f['fail'])
        if self.f['fail'][0]!='num': raise Error('fails value must be an integer literal')
        self.block(self.f['body']); self.f['calls']=self.calls
        for n,r in self.f['pins'].items():
            if self.f['mode']!='register' or r!='x9': raise Error('unsupported placement demand '+r+'; only x9 is available')
            if n not in self.env or self.env[n][0]!='u64': raise Error('pin requires function-scope scalar '+n)
            if self.calls: raise Error('x9 placement cannot survive a call boundary')
        for op,word in self.f['encodings'].items():
            if op not in ENCODINGS or word not in ENCODINGS[op]: raise Error('encoding does not implement requested '+op+' on x10,x11 -> x10')
        if len(self.f['pins'])>1: raise Error('multiple live demands for x9')
        if not self.f['body'] or self.f['body'][-1][0]!='return': raise Error('function must end with return')
class Returned(Exception):
    def __init__(self,v): self.v=v
class View:
    def __init__(self,data,start=0,n=None): self.data=data; self.start=start; self.n=len(data)-start if n is None else n
class Machine:
    def __init__(self,fs,fuel=10000000): self.fs=fs; self.fuel=fuel
    def run(self,n,args):
        f=self.fs[n]; env=dict(zip((a for a,t in f['args']),args))
        def fail(): raise Returned(f['fail'][1])
        def ev(e):
            self.fuel-=1
            if self.fuel<0: raise Error('specification fuel exhausted')
            k=e[0]
            if k=='num': return e[1]
            if k=='var': return env[e[1]]
            if k=='load':
                b=env[e[1]]; i=ev(e[2])
                if i>=b.n: fail()
                return b.data[b.start+i]
            if k=='un':
                v=ev(e[2]); return {'~':lambda:~v&MASK,'!':lambda:int(not v),'-':lambda:-v&MASK}[e[1]]()
            if k=='bin':
                a=ev(e[2]); b=ev(e[3]); op=e[1]
                return {'+':lambda:(a+b)&MASK,'-':lambda:(a-b)&MASK,'*':lambda:a*b&MASK,'&':lambda:a&b,'|':lambda:a|b,'^':lambda:a^b,'<<':lambda:(a<<(b&63))&MASK,'>>':lambda:a>>(b&63),'==':lambda:int(a==b),'!=':lambda:int(a!=b),'<':lambda:int(a<b),'>':lambda:int(a>b),'<=':lambda:int(a<=b),'>=':lambda:int(a>=b),'&&':lambda:int(bool(a) and bool(b)),'||':lambda:int(bool(a) or bool(b))}[op]()
            if k=='call':
                args=[ev(a) for a in e[2]]
                return args[0].n if e[1]=='len' else self.run(e[1],args)
        def block(ss):
            for s in ss:
                k=s[0]
                if k in ('let','set'): env[s[1]]=ev(s[2])
                elif k=='return': raise Returned(ev(s[1]))
                elif k=='store':
                    i=ev(s[2]); b=env[s[1]]
                    if i>=b.n: fail()
                    v=ev(s[3]); env[s[1]].data[b.start+i]=v&((1<<(32 if self.typeof(f,s[1])=='edit32' else 64))-1)
                elif k=='view':
                    b=env[s[2]]; lo=ev(s[3]); hi=ev(s[4])
                    if lo>hi or hi>b.n: fail()
                    env[s[1]]=View(b.data,b.start+lo,hi-lo)
                elif k=='split':
                    b=env[s[1]]; at=ev(s[2])
                    if at>b.n: fail()
                    env[s[3]]=View(b.data,b.start,at); env[s[4]]=View(b.data,b.start+at,b.n-at)
                elif k=='if': block(s[2] if ev(s[1]) else s[3])
                elif k=='while':
                    while ev(s[1]): block(s[2])
        try: block(f['body'])
        except Returned as r: return r.v
        raise Error('missing return')
    def typeof(self,f,n):
        # Only matters for stores; views inherit the element width.
        ts=dict(f['args'])
        def walk(ss):
            for s in ss:
                if s[0]=='view': ts[s[1]]=ts[s[2]]
                if s[0]=='split': ts[s[3]]=ts[s[1]]; ts[s[4]]=ts[s[1]]
                if s[0] in ('if','while'): walk(s[2]); walk(s[3])
        walk(f['body']); return ts[n]

class Native:
    def __init__(self,fs): self.fs=fs; self.lines=['.text','.p2align 2']; self.serial=0
    def emit(self,s): self.lines.append('    '+s)
    def label(self): self.serial+=1; return 'Lrill%d'%self.serial
    def imm(self,r,v):
        self.emit('movz %s, #%d'%(r,v&65535))
        for sh in (16,32,48):
            if (v>>sh)&65535: self.emit('movk %s, #%d, lsl #%d'%(r,(v>>sh)&65535,sh))
    def slot(self,n):
        return '[sp, #%d]'%self.slots[n]
    def get(self,n,r='x10'):
        if n in self.pins: self.emit('mov %s, x9'%r)
        else: self.emit('ldr %s, %s'%(r,self.slot(n)))
    def put(self,n,r='x10'):
        if n in self.pins: self.emit('mov x9, '+r)
        else: self.emit('str %s, %s'%(r,self.slot(n)))
    def temp(self):
        n='@t%d'%self.depth; self.depth+=1; self.maxdepth=max(self.maxdepth,self.depth)
        if n not in self.slots: self.slots[n]=self.next; self.next+=8
        return n
    def expr(self,e):
        k=e[0]
        if k=='num': self.imm('x10',e[1])
        elif k=='var': self.get(e[1])
        elif k=='load':
            self.expr(e[2]); self.get(e[1]+'.len','x11'); self.emit('cmp x10, x11'); self.emit('b.hs '+self.fail)
            self.get(e[1],'x11'); bits=self.types[e[1]][-2:]; self.emit('ldr %s, [x11, x10, lsl #%s]'%('w10' if bits=='32' else 'x10','2' if bits=='32' else '3'))
        elif k=='un':
            self.expr(e[2]); op=e[1]
            if op=='~': self.emit('mvn x10, x10')
            elif op=='-': self.emit('neg x10, x10')
            else: self.emit('cmp x10, #0'); self.emit('cset x10, eq')
        elif k=='bin':
            self.expr(e[2]); tmp=self.temp(); self.put(tmp); self.expr(e[3]); self.emit('mov x11, x10'); self.get(tmp); self.depth-=1; op=e[1]
            ins={'+':'add','-':'sub','*':'mul','&':'and','|':'orr','^':'eor','<<':'lsl','>>':'lsr'}
            if op in ins:
                key={'+':'add','-':'sub','^':'xor','&':'and','|':'or'}.get(op)
                if key in self.f['encodings']: self.emit('.inst 0x%08x'%self.f['encodings'][key])
                else: self.emit(ins[op]+' x10, x10, x11')
            elif op in ('&&','||'):
                self.emit('cmp x10, #0'); self.emit('cset x10, ne'); self.emit('cmp x11, #0'); self.emit('cset x11, ne'); self.emit(('and' if op=='&&' else 'orr')+' x10, x10, x11')
            else:
                self.emit('cmp x10, x11'); self.emit('cset x10, '+{'==':'eq','!=':'ne','<':'lo','>':'hi','<=':'ls','>=':'hs'}[op])
        elif k=='call':
            n,args=e[1:]
            if n=='len': self.get(args[0][1]+'.len'); return
            held=[]
            for a,(_,t) in zip(args,self.fs[n]['args']):
                if t=='u64': self.expr(a); tmp=self.temp(); self.put(tmp); held.append(tmp)
                else:
                    for name in (a[1],a[1]+'.len'):
                        self.get(name); tmp=self.temp(); self.put(tmp); held.append(tmp)
            for i,tmp in enumerate(held):
                self.get(tmp)
                if i<8: self.emit('mov x%d, x10'%i)
                else: self.emit('str x10, [sp, #%d]'%((i-8)*8))
            self.emit('bl _'+n); self.emit('mov x10, x0'); self.depth-=len(held)
    def block(self,ss):
        for s in ss:
            k=s[0]
            if k in ('let','set'): self.expr(s[2]); self.put(s[1])
            elif k=='store':
                self.expr(s[2]); self.get(s[1]+'.len','x11'); self.emit('cmp x10, x11'); self.emit('b.hs '+self.fail)
                tmp=self.temp(); self.put(tmp); self.expr(s[3]); self.get(tmp,'x11'); self.get(s[1],'x12'); bits=self.types[s[1]][-2:]; self.emit('str %s, [x12, x11, lsl #%s]'%('w10' if bits=='32' else 'x10','2' if bits=='32' else '3')); self.depth-=1
            elif k=='return': self.expr(s[1]); self.emit('mov x0, x10'); self.emit('b '+self.end)
            elif k in ('if','while'):
                head=self.label(); alt=self.label(); end=self.label(); self.lines.append(head+':'); self.expr(s[1]); self.emit('cbz x10, '+alt); self.block(s[2]); self.emit('b '+(head if k=='while' else end)); self.lines.append(alt+':'); self.block(s[3]); self.lines.append(end+':')
            elif k=='view':
                self.expr(s[3]); tmp=self.temp(); self.put(tmp); self.expr(s[4]); self.get(tmp,'x11'); self.emit('cmp x11, x10'); self.emit('b.hi '+self.fail); self.get(s[2]+'.len','x12'); self.emit('cmp x10, x12'); self.emit('b.hi '+self.fail); self.emit('sub x10, x10, x11'); self.put(s[1]+'.len'); self.get(s[2],'x10'); self.emit('add x10, x10, x11, lsl #%s'%('2' if self.types[s[2]][-2:]=='32' else '3')); self.put(s[1]); self.depth-=1
            elif k=='split':
                self.expr(s[2]); self.get(s[1]+'.len','x11'); self.emit('cmp x10, x11'); self.emit('b.hi '+self.fail); self.put(s[3]+'.len'); self.emit('sub x11, x11, x10'); self.put(s[4]+'.len','x11'); self.get(s[1],'x11'); self.put(s[3],'x11'); self.emit('add x10, x11, x10, lsl #%s'%('2' if self.types[s[1]][-2:]=='32' else '3')); self.put(s[4])
    def function(self,f):
        self.f=f; self.slots={}; self.types={}; self.pins=f['pins']; self.next=64; self.depth=0; self.maxdepth=0
        def add(n,t):
            if n not in self.slots:
                self.slots[n]=self.next; self.next+=8; self.types[n]=t
                if t!='u64': self.slots[n+'.len']=self.next; self.next+=8
        for n,t in f['args']: add(n,t)
        def walk(ss):
            for s in ss:
                if s[0]=='let': add(s[1],'u64')
                elif s[0]=='view': add(s[1],self.types[s[2]])
                elif s[0]=='split': add(s[3],self.types[s[1]]); add(s[4],self.types[s[1]])
                elif s[0] in ('if','while'): walk(s[2]); walk(s[3])
        walk(f['body']); self.fail=self.label(); self.end=self.label(); start=len(self.lines)
        self.lines+=['.globl _'+f['name'],'.p2align 2','_'+f['name']+':']; self.emit('stp x29, x30, [sp, #-16]!'); self.emit('mov x29, sp'); framepos=len(self.lines); self.emit('FRAME')
        i=0
        for n,t in f['args']:
            for sn in ([n] if t=='u64' else [n,n+'.len']):
                if i<8: self.emit('mov x10, x%d'%i)
                else: self.emit('ldr x10, [x29, #%d]'%(16+(i-8)*8))
                if t!='u64' and sn.endswith('.len'): self.emit('mov w10, w10')
                self.put(sn); i+=1
        self.block(f['body']); self.lines.append(self.fail+':'); self.imm('x0',f['fail'][1]); self.lines.append(self.end+':'); self.emit('mov sp, x29'); self.emit('ldp x29, x30, [sp], #16'); self.emit('ret'); self.lines.append('_rill_end_'+f['name']+':')
        size=(self.next+15)//16*16
        if size>4095: raise Error('bounded frame exceeds 4095 bytes')
        self.lines[framepos]='    sub sp, sp, #%d'%size
        f['frame']=size+16; f['pin_slots']={n:self.slots[n] for n in self.pins}
    def generate(self):
        for f in self.fs.values(): self.function(f)
        return '\n'.join(self.lines)+'\n'

def parse(s): return Parser(s).parse()
def compile_object(source,out,assembly=None):
    fs=parse(source); asm=Native(fs).generate()
    directory=os.path.dirname(os.path.abspath(__file__))
    trusted=b''.join(open(os.path.join(directory,n),'rb').read() for n in ('lang.py','refinement.py','evidence.py','build.py','check.py'))
    identity=hashlib.sha256(source.encode()+b'\0'+trusted).digest()
    asm+='\n.section __TEXT,__rill,regular\n_rill_identity:\n.byte '+','.join(str(b) for b in identity)+'\n_rill_identity_end:\n'
    with tempfile.TemporaryDirectory(prefix='rill-') as td:
        p=os.path.join(td,'code.s'); open(p,'w').write(asm)
        r=subprocess.run(['clang','-arch','arm64','-c',p,'-o',out],capture_output=True,text=True)
        if r.returncode: raise Error(r.stderr)
    if any(f['pins'] for f in fs.values()):
        from refinement import validate
        validate(fs,out)
    if assembly: open(assembly,'w').write(asm)
    return fs
