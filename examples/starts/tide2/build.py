#!/usr/bin/env python3
"""Tide II: typed S-expression compiler, direct AArch64/Mach-O emission."""
import sys, re, struct, pathlib, hashlib, json

class Error(Exception): pass

def parse(text):
    tokens = re.findall(r';[^\n]*|[()]|[^\s()]+', text)
    tokens = [t for t in tokens if not t.startswith(';')]
    pos = 0
    def one():
        nonlocal pos
        if pos == len(tokens): raise Error('unexpected end of input')
        t = tokens[pos]; pos += 1
        if t == '(':
            a = []
            while pos < len(tokens) and tokens[pos] != ')': a.append(one())
            if pos == len(tokens): raise Error('unclosed parenthesis')
            pos += 1
            return a
        if t == ')': raise Error('unexpected )')
        return t
    out = []
    while pos < len(tokens): out.append(one())
    return out

def ident(s):
    return isinstance(s, str) and re.fullmatch(r'[A-Za-z_][A-Za-z_0-9]*', s)

def number(s):
    if not isinstance(s, str): return None
    try:
        n = int(s, 0)
        if not 0 <= n < 2**64: raise Error('integer literal outside u64: '+s)
        return n
    except ValueError: return None

TYPES = {'read32': (4,False), 'read64': (8,False), 'edit32': (4,True), 'edit64': (8,True)}
COND = {'eq':0, 'ne':1, 'lt':3, 'le':9, 'gt':8, 'ge':2}
MASK = 2**64-1

class Code:
    def __init__(self): self.words=[]; self.labels={}; self.fix=[]; self.serial=0
    def emit(self, w): self.words.append(w)
    def label(self, name):
        if name in self.labels: raise Error('duplicate machine label')
        self.labels[name] = len(self.words)*4
    def fresh(self): self.serial+=1; return 'L'+str(self.serial)
    def branch(self, label, cond=None, link=False):
        self.fix.append((len(self.words), label, cond, link)); self.emit(0)
    def finish(self):
        for i,label,cond,link in self.fix:
            if label not in self.labels: raise Error('missing target '+label)
            d = (self.labels[label]-i*4)//4
            bits = 19 if cond is not None else 26
            if not -(1<<(bits-1)) <= d < 1<<(bits-1): raise Error('branch out of range')
            self.words[i] = ((0x54000000 | ((d&0x7ffff)<<5) | cond) if cond is not None
                             else (0x94000000 if link else 0x14000000) | (d&0x3ffffff))
        return b''.join(struct.pack('<I',w) for w in self.words)
    def mov(self,d,s): self.emit(0xaa0003e0 | s<<16 | d)
    def imm(self,r,n):
        self.emit(0xd2800000 | (n&65535)<<5 | r)
        for shift in (16,32,48):
            v=(n>>shift)&65535
            if v: self.emit(0xf2800000 | (shift//16)<<21 | v<<5 | r)
    def load(self,r,slot,base=31,width=8):
        if slot%width or not 0<=slot//width<4096: raise Error('stack/load offset too large')
        self.emit((0xf9400000 if width==8 else 0xb9400000) | (slot//width)<<10 | base<<5 | r)
    def save(self,r,slot,base=31,width=8):
        if slot%width or not 0<=slot//width<4096: raise Error('stack/store offset too large')
        self.emit((0xf9000000 if width==8 else 0xb9000000) | (slot//width)<<10 | base<<5 | r)
    def cmp(self,a,b): self.emit(0xeb00001f | b<<16 | a<<5)

class Compiler:
    def __init__(self, forms, schedule='left'):
        if schedule not in ('left','right'): raise Error('unknown schedule')
        self.schedule=schedule; self.c=Code(); self.funcs={}; self.meta=[]
        for f in forms:
            if not isinstance(f,list) or len(f)<4 or f[0]!='fn': raise Error('expected (fn name (arguments) statements...)')
            name=f[1]
            if not ident(name) or name in self.funcs: raise Error('invalid/duplicate function name '+str(name))
            args=f[2]
            if not isinstance(args,list): raise Error('expected argument list')
            seen=set()
            for a in args:
                if not isinstance(a,list) or len(a)!=2 or not ident(a[0]) or a[0] in seen or a[1] not in set(TYPES)|{'u64'}:
                    raise Error('invalid argument '+str(a))
                seen.add(a[0])
            self.funcs[name]=f
        if not forms: raise Error('empty program')
        self.check_calls()
    def check_calls(self):
        graph={n:set() for n in self.funcs}
        def walk(x, dst):
            if isinstance(x,list):
                if x and x[0]=='call':
                    if len(x)<2 or x[1] not in self.funcs: raise Error('unknown function in '+str(x))
                    dst.add(x[1])
                for y in x: walk(y,dst)
        for n,f in self.funcs.items(): walk(f[3:],graph[n])
        active=set(); done=set()
        def visit(n):
            if n in active: raise Error('recursive calls forbidden: '+n)
            if n in done: return
            active.add(n)
            for x in graph[n]: visit(x)
            active.remove(n); done.add(n)
        for n in graph: visit(n)
        self.graph=graph
    def compile(self):
        for n,f in self.funcs.items():
            try: self.function(n,f)
            except Error as e: raise Error(n+': '+str(e))
        return self.c.finish(),self.meta
    def slot(self):
        s=self.next; self.next+=8; return s
    def readvar(self,n,r=10):
        if n not in self.vars or self.vars[n][0]!='u64': raise Error('unknown scalar '+str(n))
        if n==self.pin: self.c.mov(r,9)
        elif n in self.regs: self.c.mov(r,self.regs[n])
        else: self.c.load(r,self.vars[n][1])
    def writevar(self,n,r=10):
        if n not in self.vars or self.vars[n][0]!='u64': raise Error('unknown scalar '+str(n))
        if n==self.pin: self.c.mov(9,r)
        elif n in self.regs: self.c.mov(self.regs[n],r)
        else: self.c.save(r,self.vars[n][1])
    def function(self,n,f):
        c=self.c; start=len(c.words)*4; c.label(n)
        self.vars={}; self.next=128; self.pin=None; self.depth=0; self.fail=c.fresh(); self.ret=c.fresh()
        for name,t in f[2]:
            self.vars[name]=(t,self.slot(), self.slot() if t in TYPES else None)
        body=f[3:]
        for stmt in body:
            if isinstance(stmt,list) and stmt and stmt[0]=='pin':
                if len(stmt)!=3 or stmt[2]!='x9' or self.pin is not None: raise Error('only one pin to x9 is supported')
                self.pin=stmt[1]
        if self.pin and self.graph[n]: raise Error('x9 demand cannot survive a call; demanded program refused')
        candidates={a for a,t in f[2] if t=='u64'}
        def discover(x):
            if isinstance(x,list):
                if len(x)==3 and x[0]=='let' and ident(x[1]): candidates.add(x[1])
                for y in x: discover(y)
        discover(body)
        counts={a:0 for a in candidates}
        def count(x):
            if isinstance(x,str) and x in counts: counts[x]+=1
            elif isinstance(x,list):
                for y in x: count(y)
        count(body)
        ranked=sorted((a for a in candidates if a!=self.pin),key=lambda a:(-counts[a],a))[:10]
        self.regs={a:19+i for i,a in enumerate(ranked)}
        saved=[(r,self.slot()) for r in self.regs.values()]
        c.emit(0xa9bf7bfd); c.emit(0x910003fd)
        frame_at=len(c.words); c.emit(0)
        for r,slot in saved: c.save(r,slot)
        argi=0
        for name,t in f[2]:
            for j in range(2 if t in TYPES else 1):
                width=4 if t in TYPES and j==1 else 8
                if argi<8:
                    if width==4: c.emit(0x2a0003ea | argi<<16); r=10
                    else: r=argi
                else:
                    c.load(10,16+(argi-8)*8,29,width); r=10
                c.save(r,self.vars[name][1+j])
                if t=='u64' and name==self.pin: c.mov(9,r)
                elif t=='u64' and name in self.regs: c.mov(self.regs[name],r)
                argi+=1
        # The host promises live storage. Disjointness is checked at all entries.
        bufs=[(a,t) for a,t in f[2] if t in TYPES]
        for i,(a,ta) in enumerate(bufs):
            for b,tb in bufs[i+1:]:
                if TYPES[ta][1] or TYPES[tb][1]: self.noalias(a,b)
        for s in body: self.stmt(s)
        # Falling through is defined as failure, avoiding stale register results.
        c.label(self.fail); c.imm(0,MASK); c.branch(self.ret)
        c.label(self.ret)
        frame=(self.next+15)//16*16
        if frame>4080: raise Error('bounded frame exceeds 4080 bytes')
        c.words[frame_at]=0xd10003ff | frame<<10
        for r,slot in saved: c.load(r,slot)
        c.emit(0x910003ff | frame<<10); c.emit(0xa8c17bfd); c.emit(0xd65f03c0)
        self.meta.append({'name':n,'offset':start,'size':len(c.words)*4-start,'frame':frame,'pin':self.pin})
    def noalias(self,a,b):
        c=self.c; done=c.fresh()
        for name,ptr,end in ((a,10,11),(b,12,13)):
            t,s,l=self.vars[name]; c.load(ptr,s); c.load(end,l)
            c.cmp(end,31); c.branch(done,0)
            c.emit(0x8b000000 | end<<16 | (2 if TYPES[t][0]==4 else 3)<<10 | ptr<<5 | end)
        c.cmp(10,13); c.branch(done,2)
        c.cmp(12,11); c.branch(done,2)
        c.branch(self.fail); c.label(done)
    def buf(self,b):
        if not isinstance(b,str) or b not in self.vars or self.vars[b][0] not in TYPES: raise Error('unknown buffer '+str(b))
        return self.vars[b]
    def address(self,b,idx,reg=12,count=1):
        t,s,l=self.buf(b); c=self.c
        self.expr(idx); c.load(11,l)
        if count>1:
            c.imm(13,count); c.cmp(11,13); c.branch(self.fail,3)
            c.emit(0xd1000000 | (count-1)<<10 | 11<<5 | 11)
        c.cmp(10,11); c.branch(self.fail,2)
        c.load(reg,s)
        c.emit(0x8b000000 | 10<<16 | (2 if TYPES[t][0]==4 else 3)<<10 | reg<<5 | reg)
        return t
    def expr(self,e):
        c=self.c
        if isinstance(e,str):
            v=number(e)
            if v is not None: c.imm(10,v)
            else: self.readvar(e)
            return
        if not isinstance(e,list) or not e: raise Error('expected scalar expression')
        op=e[0]
        if op=='len' and len(e)==2: c.load(10,self.buf(e[1])[2]); return
        if op=='load' and len(e)==3:
            t=self.address(e[1],e[2]); c.load(10,0,12,TYPES[t][0]); return
        if op=='not' and len(e)==2:
            self.expr(e[1]); c.emit(0xaa2003ea | 10<<16); return
        if op=='call': self.call(e); return
        if op=='encoded' and len(e)==5:
            choices={'add':0x8b0a016a,'sub':0xcb0a016a,'mul':0x9b0a7d6a,
                     'and':0x8a0a016a,'or':0xaa0a016a,'xor':0xca0a016a,
                     'shl':0x9aca216a,'shr':0x9aca256a}
            if not isinstance(e[1],str) or e[1] not in choices or number(e[2])!=choices[e[1]]:
                raise Error('encoding does not implement the declared operation in x10/x11')
            self.expr([e[1],e[3],e[4]])
            if c.words[-1]!=choices[e[1]]: raise Error('requested exact encoding cannot be satisfied by this schedule')
            return
        if op in ('add','sub') and len(e)==3:
            immediate=number(e[2])
            if immediate is not None and immediate<4096:
                self.expr(e[1]); c.emit((0x91000000 if op=='add' else 0xd1000000) | immediate<<10 | 10<<5 | 10); return
        if op in {'add','sub','mul','and','or','xor','shl','shr'}|set(COND) and len(e)==3:
            temp=14+self.depth if self.pure(e) and self.depth<4 else None
            slot=self.slot() if temp is None else None
            self.depth+=1
            def keep():
                if temp is None: c.save(10,slot)
                else: c.mov(temp,10)
            def recover(r):
                if temp is None: c.load(r,slot)
                else: c.mov(r,temp)
            if self.schedule=='left' or not self.pure(e):
                self.expr(e[1]); keep(); self.expr(e[2]); recover(11)
            else:
                self.expr(e[2]); keep(); self.expr(e[1]); c.mov(11,10); recover(10)
            self.depth-=1
            if op in COND:
                c.cmp(11,10); c.emit(0x9a9f07e0 | ((COND[op]^1)<<12) | 10)
            else:
                enc={'add':0x8b000000,'sub':0xcb000000,'mul':0x9b007c00,'and':0x8a000000,
                     'or':0xaa000000,'xor':0xca000000,'shl':0x9ac02000,'shr':0x9ac02400}[op]
                c.emit(enc | 10<<16 | 11<<5 | 10)
            return
        raise Error('unknown operation or wrong arity: '+str(e))
    def pure(self,e):
        return not isinstance(e,list) or (bool(e) and e[0]!="call" and all(self.pure(x) for x in e[1:]))
    def view(self,a):
        if isinstance(a,str):
            t,s,l=self.buf(a); return a,t,s,l,('0',('len',a))
        if not isinstance(a,list) or len(a)!=4 or a[0]!='view': raise Error('expected buffer or (view buffer start count)')
        b,start,n=a[1:]; t,s,l=self.buf(b); c=self.c
        ss=self.slot(); ns=self.slot(); ps=self.slot()
        self.expr(start); c.save(10,ss); c.load(11,l); c.cmp(10,11); c.branch(self.fail,8)
        self.expr(n); c.save(10,ns); c.load(11,l); c.load(12,ss)
        c.emit(0xcb000000 | 12<<16 | 11<<5 | 11); c.cmp(10,11); c.branch(self.fail,8)
        c.load(11,s); c.load(10,ss)
        c.emit(0x8b000000 | 10<<16 | (2 if TYPES[t][0]==4 else 3)<<10 | 11<<5 | 10)
        c.save(10,ps)
        return b,t,ps,ns,(start,n)
    def call(self,e):
        if len(e)<2 or e[1] not in self.funcs: raise Error('unknown function')
        args=self.funcs[e[1]][2]
        if len(e)-2!=len(args): raise Error('call arity for '+e[1])
        loans=[]; slots=[]; c=self.c
        for actual,(_,want) in zip(e[2:],args):
            if want=='u64':
                self.expr(actual); s=self.slot(); c.save(10,s); slots.append(s)
            else:
                root,got,s,l,interval=self.view(actual)
                if TYPES[got][0]!=TYPES[want][0] or (TYPES[want][1] and not TYPES[got][1]): raise Error('buffer capability mismatch')
                for r,edit,span in loans:
                    if r==root and (edit or TYPES[want][1]) and not self.disjoint(span,interval):
                        raise Error('conflicting loans of '+root+' (edit overlaps another argument)')
                loans.append((root,TYPES[want][1],interval)); slots.extend([s,l])
        if len(slots)>24: raise Error('at most 24 ABI words per call')
        for i,s in enumerate(slots):
            if i<8: c.load(i,s)
            else: c.load(10,s); c.save(10,(i-8)*8)
        c.branch(e[1],link=True); c.mov(10,0)
    def disjoint(self,a,b):
        # Constant intervals and exact adjacent partitions are proved structurally.
        sa,na=a; sb,nb=b
        nums=[number(x) for x in (sa,na,sb,nb)]
        if all(x is not None for x in nums):
            x,n,y,m=nums; return x+n<=y or y+m<=x
        def end(s,n): return n if s=='0' else ['add',s,n]
        return end(sa,na)==sb or end(sb,nb)==sa
    def condition(self,e,target,nop=False):
        self.expr(e)
        if isinstance(e,list) and len(e)==3 and e[0] in COND:
            self.c.words.pop() # CSET materialization is unnecessary for a branch.
            cond=COND[e[0]]^1
        else:
            self.c.cmp(10,31); cond=0
        if nop: self.c.emit(0xd503201f)
        self.c.branch(target,cond)
    def preserves_address(self,e):
        return not isinstance(e,list) or (bool(e) and e[0] not in ('load','call') and all(self.preserves_address(x) for x in e[1:]))
    def stmt(self,s):
        if not isinstance(s,list) or not s: raise Error('expected statement')
        c=self.c; op=s[0]
        if op=='let' and len(s)==3 and ident(s[1]):
            if s[1] in self.vars: raise Error('duplicate local '+s[1])
            self.expr(s[2]); self.vars[s[1]]=('u64',self.slot(),None); self.writevar(s[1]); return
        if op=='pin' and len(s)==3:
            if s != ['pin',self.pin,'x9']: raise Error('unsupported or non-top-level pin demand')
            if s[1] not in self.vars or self.vars[s[1]][0]!='u64': raise Error('pin needs a declared scalar')
            return
        if op=='set' and len(s)==3: self.expr(s[2]); self.writevar(s[1]); return
        if op=='store' and len(s)==4:
            t=self.buf(s[1])[0]
            if not TYPES[t][1]: raise Error('store through read capability')
            self.address(s[1],s[2])
            slot=None if self.preserves_address(s[3]) else self.slot()
            if slot is not None: c.save(12,slot)
            self.expr(s[3])
            if slot is not None: c.load(12,slot)
            c.save(10,0,12,TYPES[t][0]); return
        if op=='return' and len(s)==2:
            self.expr(s[1]); c.mov(0,10); c.branch(self.ret); return
        if op=='if' and len(s) in (3,4):
            a=c.fresh(); b=c.fresh(); self.condition(s[1],a,self.schedule=='right'); self.block(s[2]); c.branch(b); c.label(a)
            if len(s)==4: self.block(s[3])
            c.label(b); return
        if op=='while' and len(s)==3:
            a=c.fresh(); b=c.fresh(); c.label(a); self.condition(s[1],b)
            self.block(s[2]); c.branch(a); c.label(b); return
        if op=='exact' and s==['exact','0xd503201f']: c.emit(0xd503201f); return
        if op=='simd-or' and len(s)==7:
            # Two u64 lanes. All three views are checked before touching memory.
            dst,di,a,ai,b,bi=s[1:]
            if self.buf(dst)[0]!='edit64' or self.buf(a)[0] not in ('read64','edit64') or self.buf(b)[0] not in ('read64','edit64'):
                raise Error('simd-or requires 64-bit buffers and editable destination')
            slots=[]
            for buf,idx in ((dst,di),(a,ai),(b,bi)):
                self.address(buf,idx,count=2); q=self.slot(); c.save(12,q); slots.append(q)
            c.load(12,slots[1]); c.emit(0x3dc00180) # ldr q0,[x12]
            c.load(12,slots[2]); c.emit(0x3dc00181) # ldr q1,[x12]
            c.emit(0x4ea11c00) # orr v0.16b,v0.16b,v1.16b
            c.load(12,slots[0]); c.emit(0x3d800180); return
        raise Error('unknown statement or wrong arity: '+str(s))
    def block(self,b):
        if not isinstance(b,list) or not b or b[0]!='do': raise Error('expected (do statements...)')
        before=dict(self.vars)
        for s in b[1:]: self.stmt(s)
        # Locals cannot escape a path that may not execute.
        self.vars=before

def compile_source(path,schedule='left'):
    try: return Compiler(parse(pathlib.Path(path).read_text()),schedule).compile()
    except (OSError,UnicodeError) as e: raise Error(str(e))

def macho(code,meta):
    # One executable text section, no imports, all calls resolved inside this section.
    strings=b'\0'; symbols=b''
    for f in meta:
        name=('_'+f['name']).encode()+b'\0'; off=len(strings); strings+=name
        symbols+=struct.pack('<IBBHQ',off,0x0f,1,0,f['offset'])
    cmds=152+24+24; textoff=32+cmds; symoff=(textoff+len(code)+7)&~7; stroff=symoff+len(symbols)
    hdr=struct.pack('<8I',0xfeedfacf,0x100000c,0,1,3,cmds,0,0)
    seg=struct.pack('<II16sQQQQiiII',0x19,152,b'\0'*16,0,len(code),textoff,len(code),7,5,1,0)
    sec=struct.pack('<16s16sQQIIIIIIII',b'__text',b'__TEXT',0,len(code),textoff,2,0,0,0x80000400,0,0,0)
    sym=struct.pack('<6I',2,24,symoff,len(meta),stroff,len(strings))
    version=struct.pack('<6I',0x32,24,1,0x000b0000,0,0)
    return hdr+seg+sec+sym+version+code+b'\0'*(symoff-textoff-len(code))+symbols+strings

def main():
    if len(sys.argv) not in (3,5) or (len(sys.argv)==5 and sys.argv[3]!='--schedule'):
        raise Error('usage: python3 -B build.py input.src /absolute/output.o [--schedule left|right]')
    schedule=sys.argv[4] if len(sys.argv)==5 else 'left'
    code,meta=compile_source(sys.argv[1],schedule)
    pathlib.Path(sys.argv[2]).write_bytes(macho(code,meta))
    print('Tide II: %d functions, %d text bytes, max frame %d, schedule %s' % (len(meta),len(code),max(f['frame'] for f in meta),schedule))

if __name__=='__main__':
    try: main()
    except (Error,RecursionError,TypeError,IndexError,KeyError) as e: print('Tide II error: '+str(e),file=sys.stderr); sys.exit(1)
