"""Loom: checked scalar assembly with structured syntax. No external Python packages."""
import re
from dataclasses import dataclass

MAX = (1 << 64) - 1
class Error(Exception):
    pass

def need(ok, msg):
    if not ok:
        raise Error(msg)

TOKEN = re.compile(r'\s+|//[^\n]*|0x[0-9a-fA-F]+|[0-9]+|[A-Za-z_][A-Za-z_0-9]*|==|!=|<=|>=|<<|>>|&&|\|\||[{}()\[\],:;@.+*/%~!&|^<>=-]')
class Parser:
    def __init__(self, text):
        self.ts = []
        pos = 0
        for m in TOKEN.finditer(text):
            need(m.start() == pos, 'invalid character near ' + repr(text[pos:pos+20]))
            t = m.group()
            if not t.isspace() and not t.startswith('//'):
                self.ts.append((t, text.count('\n', 0, m.start()) + 1))
            pos = m.end()
        need(pos == len(text), 'invalid trailing input')
        self.ts.append(('<eof>', text.count('\n')+1))
        self.i = 0
    def peek(self): return self.ts[self.i][0]
    def pop(self, expected=None):
        t, line = self.ts[self.i]
        need(expected is None or t == expected, f'line {line}: expected {expected}, found {t}')
        self.i += 1
        return t
    def name(self):
        t = self.pop()
        need(re.fullmatch('[A-Za-z_][A-Za-z_0-9]*', t) and not t.startswith('loom_') and t not in ('fn','let','pin','view','flags','if','else','while','guard','return','break','continue','nop','or4','cc_eq','cc_ne','cc_lo','cc_hs','cc_hi','cc_ls'), 'invalid or reserved name ' + t)
        return t
    def block(self):
        self.pop('{'); out = []
        while self.peek() != '}':
            need(self.peek() != '<eof>', 'unterminated block')
            out.append(self.stmt())
        self.pop('}')
        return out
    def stmt(self):
        t = self.peek()
        if t in ('let', 'pin'):
            self.pop(); n = self.name(); pin = None
            if t == 'pin': self.pop('@'); pin = self.name()
            self.pop('='); e = self.expr(); self.pop(';')
            return ('let', n, pin, e)
        if t == 'flags':
            self.pop(); n = self.name(); self.pop('='); a = self.expr(); self.pop(','); b = self.expr(); self.pop(';')
            return ('flags', n, a, b)
        if t == 'view':
            self.pop(); n = self.name(); self.pop('='); b = self.name(); self.pop('[')
            start = self.expr(); self.pop(':'); count = self.expr(); self.pop(']'); self.pop(';')
            return ('view', n, b, start, count)
        if t in ('if', 'while'):
            self.pop(); e = self.expr(); body = self.block(); other = []
            if t == 'if' and self.peek() == 'else': self.pop(); other = self.block()
            return (t, e, body, other)
        if t == 'guard':
            self.pop(); e = self.expr(); self.pop('else'); r = self.expr(); self.pop(';')
            return ('guard', e, r)
        if t == 'return':
            self.pop(); e = self.expr(); self.pop(';'); return ('return', e)
        if t in ('break', 'continue'):
            self.pop(); self.pop(';'); return (t,)
        if t == 'nop':
            self.pop(); e = self.expr(); self.pop(';'); return ('nop', e)
        if t == 'or4':
            self.pop(); self.pop('('); args = []
            for i in range(6):
                args.append(self.expr())
                if i < 5: self.pop(',')
            self.pop(')'); self.pop(';'); return ('or4', args)
        e = self.expr()
        if self.peek() == '=':
            self.pop(); r = self.expr(); self.pop(';'); return ('set', e, r)
        self.pop(';'); return ('do', e)
    PREC = {'||':1,'&&':2,'|':3,'^':4,'&':5,'==':6,'!=':6,'<':7,'>':7,'<=':7,'>=':7,'<<':8,'>>':8,'+':9,'-':9,'*':10}
    def expr(self, level=0):
        t = self.pop()
        if t in ('~','!','-'): e = ('un', t, self.expr(11))
        elif t == '(':
            e = self.expr(); self.pop(')')
        elif re.fullmatch(r'0x[0-9a-fA-F]+|[0-9]+', t):
            v = int(t, 16 if t.startswith('0x') else 10)
            need(v <= MAX, 'integer outside u64'); e = ('num', v)
        elif re.fullmatch('[A-Za-z_][A-Za-z_0-9]*', t):
            e = ('var', t)
            if self.peek() == '(':
                self.pop(); args = []
                if self.peek() != ')':
                    args.append(self.expr())
                    while self.peek() == ',': self.pop(); args.append(self.expr())
                self.pop(')'); e = ('call', t, args)
            elif self.peek() == '.':
                self.pop(); self.pop('len'); e = ('len', t)
            elif self.peek() == '[':
                self.pop(); idx = self.expr(); self.pop(']'); e = ('load', t, idx)
        else: raise Error('expected expression, found ' + t)
        while self.peek() in self.PREC and self.PREC[self.peek()] >= level:
            op = self.pop(); e = ('bin', op, e, self.expr(self.PREC[op]+1))
        return e
    def parse(self):
        fs = []
        while self.peek() != '<eof>':
            self.pop('fn'); name = self.name(); self.pop('('); args = []
            while self.peek() != ')':
                n = self.name(); self.pop(':'); ty = self.pop()
                need(ty in ('read32','edit32','read64','edit64','u64'), 'unknown type ' + ty)
                args.append((n,ty))
                if self.peek() != ')': self.pop(',')
            self.pop(')'); fs.append((name, args, self.block()))
        need(fs, 'empty program')
        return fs

@dataclass(eq=False)
class Sym:
    name: str
    ty: str
    slot: int
    root: object = None
    region: object = None
    pin: str = None
    span: object = None
    @property
    def buf(self): return self.ty.startswith(('read','edit'))
    @property
    def edit(self): return self.ty.startswith('edit')
    @property
    def shift(self): return 2 if self.ty.endswith('32') else 3

class Function:
    def __init__(self, name, args, body):
        self.name, self.rawargs, self.rawbody = name, args, body
        self.nextslot = 0; self.symbols = []; self.calls = set(); self.pinned = None
    def new(self, name, ty, **kw):
        s = Sym(name, ty, self.nextslot, **kw)
        self.nextslot += 2 if s.buf else 1
        if s.root is None:
            s.root = s
            if s.buf: s.span = (0, None)
        self.symbols.append(s)
        return s

class Verify:
    def __init__(self, text):
        raw = Parser(text).parse(); self.fs = {}
        for n,a,b in raw:
            need(n not in self.fs and n != 'or4', 'duplicate or reserved function ' + n)
            self.fs[n] = Function(n,a,b)
        for f in self.fs.values():
            env = {}; f.args = []
            for n,t in f.rawargs:
                need(n not in env, 'duplicate parameter ' + n)
                s = f.new(n,t); env[n] = s; f.args.append(s)
            f.body = self.block(f, f.rawbody, env, 0)
            need(self.returns(f.body), f'{f.name}: possible fallthrough; end with return')
        done = set()
        def visit(n, path):
            need(n not in path, 'recursive call cycle; stack must be bounded')
            if n in done: return
            for c in self.fs[n].calls: visit(c, path+[n])
            done.add(n)
        for n in self.fs: visit(n, [])
    def returns(self, body):
        for s in body:
            if s[0] == 'return': return True
            if s[0] == 'if' and self.returns(s[2]) and self.returns(s[3]): return True
        return False
    def get(self, env, n, buf=None):
        need(n in env, 'unknown name ' + str(n)); s = env[n]
        if buf is not None: need(s.buf if buf else s.ty == 'u64', f'{n}: expected ' + ('buffer' if buf else 'u64'))
        return s
    def expr(self, f, e, env, buffer=False):
        k = e[0]
        if buffer:
            need(k == 'var', 'buffer argument must be a named view')
            return ('var', self.get(env,e[1],True))
        if k == 'num': return e
        if k == 'var': return ('var',self.get(env,e[1],False))
        if k == 'len': return ('len',self.get(env,e[1],True))
        if k == 'load': return ('load',self.get(env,e[1],True),self.expr(f,e[2],env))
        if k == 'un': return ('un',e[1],self.expr(f,e[2],env))
        if k == 'bin': return ('bin',e[1],self.expr(f,e[2],env),self.expr(f,e[3],env))
        if k == 'call':
            if e[1] in ('cc_eq','cc_ne','cc_lo','cc_hs','cc_hi','cc_ls'):
                need(len(e[2])==1 and e[2][0][0]=='var', 'condition requires a named flags snapshot')
                token = self.get(env,e[2][0][1]); need(token.ty=='nzcv','condition requires flags')
                return ('cc',e[1][3:],token)
            need(e[1] in self.fs, 'unknown operation/function ' + e[1])
            callee = self.fs[e[1]]; need(len(e[2]) == len(callee.rawargs), e[1]+': argument count')
            args = []; bufs = []
            for ex, (_,ty) in zip(e[2],callee.rawargs):
                x = self.expr(f,ex,env,ty != 'u64'); args.append(x)
                if ty != 'u64':
                    s = x[1]
                    need(s.ty[-2:] == ty[-2:] and (not ty.startswith('edit') or s.edit), e[1]+': buffer type/access mismatch')
                    bufs.append((s,ty.startswith('edit')))
            checks = self.loans(e[1],bufs)
            f.calls.add(e[1]); return ('call',e[1],args,checks)
        raise Error('invalid expression')
    def loans(self, name, bufs):
        checks = []
        for i,(a,ae) in enumerate(bufs):
            for b,be in bufs[:i]:
                if (ae or be) and a.root is b.root:
                    # Same capability is a definite conflict, even if its runtime count could be zero.
                    need(a is not b and (a.region is None or a.region != b.region), name+': conflicting loans of ' + a.name + ' and ' + b.name)
                    if a.span and b.span and a.span[1] is not None and b.span[1] is not None:
                        x,n = a.span; y,m = b.span
                        need(n==0 or m==0 or x+n<=y or y+m<=x, name+': statically overlapping loans '+a.name+' and '+b.name)
                    else:
                        checks.append((a,b))
        return checks
    def block(self, f, body, env, loop):
        env = dict(env); out = []
        for s in body:
            k = s[0]
            if k == 'let':
                _,n,p,e = s; need(n not in env, 'duplicate name '+n)
                e = self.expr(f,e,env)
                if p:
                    need(p == 'x9', 'unsatisfiable register demand '+p+'; supported pin: x9')
                    need(f.pinned is None, 'x9 already owned by another local')
                sym = f.new(n,'u64',pin=p); env[n] = sym
                if p: f.pinned = sym
                out.append(('let',sym,e))
            elif k == 'flags':
                _,n,a,b = s; need(n not in env,'duplicate name '+n)
                a = self.expr(f,a,env); b = self.expr(f,b,env)
                sym = f.new(n,'nzcv'); env[n] = sym; out.append(('flags',sym,a,b))
            elif k == 'view':
                _,n,b,st,ct = s; need(n not in env,'duplicate name '+n)
                b = self.get(env,b,True); st = self.expr(f,st,env); ct = self.expr(f,ct,env)
                span = (b.span[0]+st[1],ct[1]) if b.span and st[0]=='num' and ct[0]=='num' else None
                sym = f.new(n,b.ty,root=b.root,region=(b.name,repr(st),repr(ct)),span=span); env[n] = sym
                out.append(('view',sym,b,st,ct))
            elif k in ('if','while'):
                out.append((k,self.expr(f,s[1],env),self.block(f,s[2],env,loop+(k=='while')),self.block(f,s[3],env,loop)))
            elif k in ('break','continue'):
                need(loop > 0,k+' outside loop'); out.append(s)
            elif k == 'guard': out.append((k,self.expr(f,s[1],env),self.expr(f,s[2],env)))
            elif k in ('return','do'): out.append((k,self.expr(f,s[1],env)))
            elif k == 'set':
                lhs = self.expr(f,s[1],env); need(lhs[0] in ('var','load'),'assignment target must be scalar or buffer element')
                if lhs[0] == 'load': need(lhs[1].edit,'cannot edit read buffer '+lhs[1].name)
                out.append((k,lhs,self.expr(f,s[2],env)))
            elif k == 'nop':
                need(s[1] == ('num',0xd503201f),'exact encoding rejected; only architectural NOP 0xd503201f is admitted')
                out.append(('nop',))
            elif k == 'or4':
                args = [self.expr(f,x,env,i%2==0) for i,x in enumerate(s[1])]
                need(args[0][1].edit,'or4 destination is read-only')
                need(all(args[i][1].ty.endswith('64') for i in (0,2,4)), 'or4 requires 64-bit views')
                checks = self.loans('or4',[(args[i][1],i==0) for i in (0,2,4)])
                out.append((k,args,checks))
            else: raise Error('unknown statement '+k)
        return out

class Emit:
    def __init__(self, program):
        self.p = program; self.lines = ['.section __TEXT,__text,regular,pure_instructions']; self.serial = 0
    def a(self, s): self.lines.append('    '+s)
    def label(self): self.serial += 1; return 'L_loom_'+str(self.serial)
    def mark(self, l): self.lines.append(l+':')
    def imm(self, reg, v):
        self.a(f'movz {reg}, #{v & 65535}')
        for i in range(1,4):
            if (v >> (16*i)) & 65535: self.a(f'movk {reg}, #{(v >> (16*i)) & 65535}, lsl #{16*i}')
    def alloc(self):
        s = self.slot; self.slot += 1; self.high = max(self.high,self.slot); return s
    def off(self,s): return self.outsize + s*8
    def load(self,r,s): self.a(f'ldr {r}, [sp, #{self.off(s)}]')
    def save(self,r,s): self.a(f'str {r}, [sp, #{self.off(s)}]')
    def read(self,s):
        if s.pin: self.a('mov x10, '+s.pin)
        else: self.load('x10',s.slot)
    def write(self,s):
        if s.pin: self.a('mov '+s.pin+', x10')
        else: self.save('x10',s.slot)
    def fail_if(self, condition): self.a('b.'+condition+' '+self.fail)
    def address(self,b,idx,width=1):
        self.expr(idx); self.load('x11',b.slot+1)
        if width == 1:
            self.a('cmp x10, x11'); self.fail_if('hs')
        else:
            self.a('cmp x11, #4'); self.fail_if('lo')
            self.a('sub x11, x11, #4'); self.a('cmp x10, x11'); self.fail_if('hi')
        self.load('x11',b.slot); self.a(f'add x10, x11, x10, lsl #{b.shift}')
    def loans(self, checks):
        for a,b in checks:
            # Views are bounded within a live root, so endpoint arithmetic cannot wrap under the ABI promise.
            done = self.label(); self.load('x10',a.slot+1); self.a('cbz x10, '+done)
            self.load('x11',b.slot+1); self.a('cbz x11, '+done)
            self.load('x12',a.slot); self.load('x13',b.slot)
            self.a(f'add x10, x12, x10, lsl #{a.shift}')
            self.a(f'add x11, x13, x11, lsl #{b.shift}')
            self.a('cmp x12, x11'); self.a('b.hs '+done)
            self.a('cmp x13, x10'); self.fail_if('lo'); self.mark(done)
    def expr(self,e):
        base = self.slot; k = e[0]
        if k == 'num': self.imm('x10',e[1])
        elif k == 'var': self.read(e[1])
        elif k == 'len': self.load('x10',e[1].slot+1)
        elif k == 'load':
            self.address(e[1],e[2]); self.a('ldr '+('w10' if e[1].shift==2 else 'x10')+', [x10]')
        elif k == 'un':
            self.expr(e[2])
            if e[1] == '~': self.a('mvn x10, x10')
            elif e[1] == '-': self.a('neg x10, x10')
            else: self.a('cmp x10, #0'); self.a('cset x10, eq')
        elif k == 'bin':
            op = e[1]
            if op in ('&&','||'):
                end = self.label(); self.expr(e[2]); self.a('cmp x10, #0'); self.a('cset x10, ne')
                self.a(('cbz' if op=='&&' else 'cbnz')+' x10, '+end)
                self.expr(e[3]); self.a('cmp x10, #0'); self.a('cset x10, ne'); self.mark(end)
            else:
                tmp = self.alloc(); self.expr(e[2]); self.save('x10',tmp); self.expr(e[3])
                self.a('mov x11, x10'); self.load('x10',tmp)
                inst = {'+':'add','-':'sub','*':'mul','&':'and','|':'orr','^':'eor','<<':'lslv','>>':'lsrv'}
                if op in inst: self.a(inst[op]+' x10, x10, x11')
                else:
                    self.a('cmp x10, x11'); self.a('cset x10, '+{'==':'eq','!=':'ne','<':'lo','>':'hi','<=':'ls','>=':'hs'}[op])
        elif k == 'cc':
            self.load('x10',e[2].slot); self.a('msr nzcv, x10'); self.a('cset x10, '+e[1])
        elif k == 'call':
            self.loans(e[3])
            args = []
            for x in e[2]:
                if x[0]=='var' and x[1].buf:
                    for s in (x[1].slot,x[1].slot+1):
                        t = self.alloc(); self.load('x10',s); self.save('x10',t); args.append(t)
                else:
                    t = self.alloc(); self.expr(x); self.save('x10',t); args.append(t)
            if self.f.pinned: self.save('x9',self.f.pinned.slot)
            for i,s in enumerate(args):
                if i<8: self.load('x'+str(i),s)
                else: self.load('x10',s); self.a(f'str x10, [sp, #{(i-8)*8}]')
            self.a('bl _'+e[1])
            if self.f.pinned: self.load('x9',self.f.pinned.slot)
            self.a('mov x10, x0')
        else: raise Error('internal expression error')
        self.slot = base
    def block(self,body,loops=None):
        for s in body:
            base = self.slot; k = s[0]
            if k == 'let': self.expr(s[2]); self.write(s[1])
            elif k == 'set':
                self.expr(s[2])
                if s[1][0] == 'var': self.write(s[1][1])
                else:
                    tmp = self.alloc(); self.save('x10',tmp); b,idx = s[1][1:]
                    self.address(b,idx); self.load('x12',tmp)
                    self.a('str '+('w12' if b.shift==2 else 'x12')+', [x10]')
            elif k == 'flags':
                tmp = self.alloc(); self.expr(s[2]); self.save('x10',tmp); self.expr(s[3])
                self.a('mov x11, x10'); self.load('x10',tmp); self.a('cmp x10, x11')
                self.a('mrs x10, nzcv'); self.save('x10',s[1].slot)
            elif k == 'view':
                _,dest,b,st,ct = s; tmp = self.alloc(); self.expr(st); self.save('x10',tmp)
                self.load('x11',b.slot+1); self.a('cmp x10, x11'); self.fail_if('hi')
                self.expr(ct); self.load('x12',tmp); self.load('x11',b.slot+1)
                self.a('sub x11, x11, x12'); self.a('cmp x10, x11'); self.fail_if('hi')
                self.save('x10',dest.slot+1); self.load('x11',b.slot)
                self.a(f'add x10, x11, x12, lsl #{b.shift}'); self.save('x10',dest.slot)
            elif k == 'return': self.expr(s[1]); self.a('mov x0, x10'); self.a('b '+self.end)
            elif k == 'do': self.expr(s[1])
            elif k == 'guard':
                ok = self.label(); self.expr(s[1]); self.a('cbnz x10, '+ok)
                self.expr(s[2]); self.a('mov x0, x10'); self.a('b '+self.end); self.mark(ok)
            elif k == 'if':
                other,end = self.label(),self.label(); self.expr(s[1]); self.a('cbz x10, '+other)
                self.block(s[2],loops); self.a('b '+end); self.mark(other); self.block(s[3],loops); self.mark(end)
            elif k == 'while':
                top,end = self.label(),self.label(); self.mark(top); self.expr(s[1]); self.a('cbz x10, '+end)
                self.block(s[2],(top,end)); self.a('b '+top); self.mark(end)
            elif k == 'break': self.a('b '+loops[1])
            elif k == 'continue': self.a('b '+loops[0])
            elif k == 'nop': self.a('.inst 0xd503201f')
            elif k == 'or4':
                self.loans(s[2])
                slots = []
                for i in (0,2,4):
                    t = self.alloc(); self.address(s[1][i][1],s[1][i+1],4); self.save('x10',t); slots.append(t)
                self.load('x10',slots[1]); self.a('ldp q0, q1, [x10]')
                self.load('x10',slots[2]); self.a('ldp q2, q3, [x10]')
                self.a('orr v0.16b, v0.16b, v2.16b'); self.a('orr v1.16b, v1.16b, v3.16b')
                self.load('x10',slots[0]); self.a('stp q0, q1, [x10]')
            self.slot = base
    def function(self,f):
        self.f = f; self.end = self.label(); self.fail = self.label()
        maxargs = max([sum(2 if ty!='u64' else 1 for _,ty in self.p.fs[n].rawargs) for n in f.calls] or [0])
        self.outsize = max(0,maxargs-8)*8
        self.outsize = (self.outsize+15)&~15
        self.slot = self.high = f.nextslot
        self.lines += ['.p2align 2','.globl _'+f.name,'_'+f.name+':']
        self.a('stp x29, x30, [sp, #-16]!'); self.a('mov x29, sp')
        framepos = len(self.lines); self.a('FRAME')
        i = 0
        for s in f.args:
            for slot in range(s.slot,s.slot+(2 if s.buf else 1)):
                if i<8: self.a(f'mov x10, x{i}')
                else: self.a(f'ldr x10, [x29, #{16+(i-8)*8}]')
                if s.buf and slot==s.slot+1: self.a('mov w10, w10')
                self.save('x10',slot); i += 1
        self.block(f.body)
        self.mark(self.fail); self.a('mov x0, #-1'); self.mark(self.end)
        frame = (self.outsize+self.high*8+15)&~15
        need(frame <= 4080,f'{f.name}: fixed frame exceeds 4080-byte compiler limit')
        self.lines[framepos] = f'    sub sp, sp, #{frame}'
        self.a(f'add sp, sp, #{frame}'); self.a('ldp x29, x30, [sp], #16'); self.a('ret')
        self.lines += ['.globl _loom_end_'+f.name,'.private_extern _loom_end_'+f.name,'_loom_end_'+f.name+':']
        f.frame = frame+16
    def run(self):
        for f in self.p.fs.values(): self.function(f)
        return '\n'.join(self.lines)+'\n'

def compile_text(text):
    p = Verify(text); asm = Emit(p).run(); return p,asm
