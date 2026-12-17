"""Sprig front end: parse, type check, enforce ephemeral loans, emit C."""
import re
from dataclasses import dataclass

class Error(Exception): pass

@dataclass
class Expr:
    c: str
    t: str = 'u64'
    root: str = ''
    lo: str = '0'
    hi: str = ''
    val: object = None

@dataclass
class Function:
    name: str
    args: list
    body: list

TOKEN = re.compile(r'\s+|//[^\n]*|0x[0-9a-fA-F]+|[0-9]+|[A-Za-z_][A-Za-z_0-9]*|->|==|!=|<=|>=|<<|>>|&&|\|\||[{}()\[\],;:@+*/%&|^~!<>=-]')
BUFS = {'read32', 'edit32', 'read64', 'edit64'}
KEYS = {'fn','var','if','else','while','return','insn','break','continue'}

class Parser:
    def __init__(self, source):
        self.ts=[]; self.pos=0; end=0
        for m in TOKEN.finditer(source):
            if m.start()!=end: raise Error('invalid character near '+repr(source[end:end+20]))
            s=m.group(); end=m.end()
            if not s.isspace() and not s.startswith('//'): self.ts.append((s, source.count('\n',0,m.start())+1))
        if end!=len(source): raise Error('invalid text at end')
        self.ts.append(('<eof>',source.count('\n')+1))
    def peek(self): return self.ts[self.pos][0]
    def pop(self):
        s=self.peek()
        if s=='<eof>': self.fail('unexpected end of input')
        self.pos+=1; return s
    def need(self,s):
        if self.peek()!=s: self.fail('expected '+s+', got '+self.peek())
        self.pop()
    def fail(self,s): raise Error('line %d: %s'%(self.ts[self.pos][1],s))
    def name(self):
        s=self.pop()
        if not re.fullmatch('[A-Za-z_][A-Za-z_0-9]*',s) or s in KEYS: self.fail('expected identifier')
        return s
    def parse(self):
        fs=[]
        while self.peek()!='<eof>':
            self.need('fn'); n=self.name(); self.need('('); args=[]
            if self.peek()!=')':
                while True:
                    a=self.name(); self.need(':'); t=self.pop()
                    if t not in BUFS|{'u64'}: self.fail('unknown argument type '+t)
                    args.append((a,t))
                    if self.peek()!=',': break
                    self.pop()
            self.need(')'); self.need('->'); self.need('u64')
            fs.append(Function(n,args,self.block()))
        if not fs: self.fail('program has no functions')
        return fs
    def block(self):
        self.need('{'); b=[]
        while self.peek()!='}':
            if self.peek()=='<eof>': self.fail('unclosed block')
            b.append(self.stmt())
        self.pop(); return b
    def stmt(self):
        s=self.pop()
        if s=='var':
            n=self.name(); pin=None
            if self.peek()=='@': self.pop(); pin=self.name()
            self.need('='); e=self.expr(); self.need(';'); return ('var',n,pin,e)
        if s in ('if','while'):
            e=self.expr(); b=self.block(); other=[]
            if s=='if' and self.peek()=='else': self.pop(); other=self.block()
            return (s,e,b,other)
        if s=='return': e=self.expr(); self.need(';'); return ('return',e)
        if s in ('break','continue'): self.need(';'); return (s,)
        if s=='insn':
            op=self.name(); args=[]
            if self.peek()!=';':
                args.append(self.expr())
                while self.peek()==',': self.pop(); args.append(self.expr())
            self.need(';'); return ('insn',op,args)
        self.pos-=1; e=self.expr()
        if self.peek()=='=':
            self.pop(); v=self.expr(); self.need(';'); return ('set',e,v)
        self.need(';'); return ('expr',e)
    PRE={'||':1,'&&':2,'|':3,'^':4,'&':5,'==':6,'!=':6,'<':7,'>':7,'<=':7,'>=':7,'<<':8,'>>':8,'+':9,'-':9,'*':10,'/':10,'%':10}
    def expr(self,level=0):
        s=self.pop()
        if s in ('~','!','-'): lhs=('un',s,self.expr(11))
        elif s=='(': lhs=self.expr(); self.need(')')
        elif re.fullmatch('0x[0-9a-fA-F]+|[0-9]+',s): lhs=('num',int(s,0) if s.startswith('0x') else int(s))
        elif re.fullmatch('[A-Za-z_][A-Za-z_0-9]*',s): lhs=('name',s)
        else: self.fail('expected expression, got '+s)
        while True:
            if self.peek()=='(':
                self.pop(); args=[]
                if self.peek()!=')':
                    args.append(self.expr())
                    while self.peek()==',': self.pop(); args.append(self.expr())
                self.need(')'); lhs=('call',lhs,args)
            elif self.peek()=='[':
                self.pop(); lo=self.expr()
                if self.peek()==':':
                    self.pop(); hi=self.expr(); self.need(']'); lhs=('slice',lhs,lo,hi)
                else: self.need(']'); lhs=('index',lhs,lo)
            else: break
        while self.peek() in self.PRE and self.PRE[self.peek()]>=level:
            op=self.pop(); rhs=self.expr(self.PRE[op]+1); lhs=('bin',op,lhs,rhs)
        return lhs

PRELUDE=r'''
#include <stdint.h>
#include <stddef.h>
typedef uint64_t V __attribute__((vector_size(16)));
typedef struct { const uint64_t *p; uint64_t n; } read64;
typedef struct { uint64_t *p; uint64_t n; } edit64;
typedef struct { const uint32_t *p; uint64_t n; } read32;
typedef struct { uint32_t *p; uint64_t n; } edit32;
static inline V vl(const void *p) { V v; __builtin_memcpy(&v,p,16); return v; }
static inline void vs(void *p,V v) { __builtin_memcpy(p,&v,16); }
'''

class Compiler:
    def __init__(self,source):
        self.fs=Parser(source).parse(); self.funcs={f.name:f for f in self.fs}
        if len(self.funcs)!=len(self.fs): raise Error('duplicate function')
        if any(f.name.startswith('_') or f.name in {'len','vec','vload','vstore','anydiff','sprig_proof'} for f in self.fs): raise Error('reserved function name')
        self.calls={f.name:set() for f in self.fs}; self.tmp=0
    def new(self): self.tmp+=1; return 'z%d'%self.tmp
    def emit(self,s): self.lines.append('    '*self.indent+s)
    def guard(self,s): self.emit('if (!('+s+')) return UINT64_MAX;')
    def scalar(self,e):
        if e.t!='u64': raise Error('expected u64, got '+e.t)
        return e
    def expr(self,a):
        k=a[0]
        if k=='num':
            if a[1]>2**64-1: raise Error('integer exceeds u64')
            return Expr('UINT64_C(%d)'%a[1],val=a[1])
        if k=='name':
            if a[1] not in self.env: raise Error('unknown name '+a[1])
            return self.env[a[1]]
        if k=='un':
            e=self.expr(a[2]); op=a[1]
            if e.t not in ('u64','v2') or (e.t=='v2' and op!='~'): raise Error('invalid unary operand')
            return Expr(('((uint64_t)(%s%s))' if e.t=='u64' else '(%s%s)')%(op,e.c),e.t)
        if k=='bin':
            l=self.expr(a[2]); op=a[1]
            if op in ('&&','||'):
                self.scalar(l); n=self.new(); self.emit('uint64_t %s = !!(%s);'%(n,l.c))
                self.emit('if (%s%s) {'%('!' if op=='||' else '',n)); self.indent+=1
                r=self.scalar(self.expr(a[3])); self.emit('%s = !!(%s);'%(n,r.c))
                self.indent-=1; self.emit('}'); return Expr(n)
            r=self.expr(a[3])
            if l.t!=r.t or l.t not in ('u64','v2'): raise Error('incompatible operands for '+op)
            if l.t=='v2' and op not in ('&','|','^','+','-'): raise Error('unsupported vector operator '+op)
            if op in ('/','%'): self.guard(r.c+' != 0')
            rc='('+r.c+' & 63)' if op in ('<<','>>') else r.c
            return Expr(('((uint64_t)((%s) %s (%s)))' if l.t=='u64' else '((%s) %s (%s))')%(l.c,op,rc),l.t)
        if k=='index':
            b=self.expr(a[1]); i=self.scalar(self.expr(a[2]))
            if b.t not in BUFS: raise Error('index requires buffer')
            self.guard(i.c+' < '+b.c+'.n')
            n=self.new(); self.emit('uint64_t %s = %s.p[%s];'%(n,b.c,i.c)); return Expr(n)
        if k=='slice':
            b=self.expr(a[1]); lo=self.scalar(self.expr(a[2])); hi=self.scalar(self.expr(a[3]))
            if b.t not in BUFS: raise Error('slice requires buffer')
            self.guard(lo.c+' <= '+hi.c+' && '+hi.c+' <= '+b.c+'.n')
            n=self.new(); self.emit('%s %s = { %s.p + %s, %s - %s };'%(b.t,n,b.c,lo.c,hi.c,lo.c))
            # Slice endpoint proofs are relative to the same immediate parent.
            return Expr(n,b.t,b.root,repr(a[2]),repr(a[3]),(b.c,a[2],a[3]))
        if k=='call': return self.call(a)
        raise Error('invalid expression')
    def call(self,a):
        if a[1][0]!='name': raise Error('call target must be a function name')
        name=a[1][1]; args=[self.expr(x) for x in a[2]]
        def arity(n):
            if len(args)!=n: raise Error(name+' needs '+str(n)+' arguments')
        if name=='len':
            arity(1)
            if args[0].t not in BUFS: raise Error('len needs buffer')
            return Expr(args[0].c+'.n')
        if name=='vec':
            arity(2)
            for e in args: self.scalar(e)
            return Expr('(V){%s,%s}'%(args[0].c,args[1].c),'v2')
        if name=='anydiff':
            arity(2)
            if any(e.t!='v2' for e in args): raise Error('anydiff needs two vectors')
            n=self.new(); self.emit('V %s = %s ^ %s;'%(n,args[0].c,args[1].c))
            return Expr('((uint64_t)((%s[0] | %s[1]) != 0))'%(n,n))
        if name in ('vload','vstore'):
            arity(2 if name=='vload' else 3); b=args[0]; i=self.scalar(args[1])
            if b.t not in ('read64','edit64'): raise Error(name+' needs a 64-bit buffer')
            self.guard(b.c+'.n >= 2 && '+i.c+' <= '+b.c+'.n - 2')
            if name=='vload':
                n=self.new(); self.emit('V %s = vl(%s.p + %s);'%(n,b.c,i.c)); return Expr(n,'v2')
            if b.t!='edit64' or args[2].t!='v2': raise Error('vstore needs edit64 and vector')
            self.emit('vs(%s.p + %s, %s);'%(b.c,i.c,args[2].c)); return Expr('UINT64_C(0)')
        if name not in self.funcs: raise Error('unknown operation '+name)
        if self.pins: raise Error('calls with pinned registers are unsupported; move call to a wrapper')
        f=self.funcs[name]; arity(len(f.args)); loans=[]; cargs=[]
        for e,(_,t) in zip(args,f.args):
            if t=='u64': self.scalar(e); cargs.append(e.c); continue
            if e.t not in BUFS or e.t[-2:]!=t[-2:] or (t.startswith('edit') and not e.t.startswith('edit')): raise Error('invalid loan type for '+name)
            for old,ot in loans:
                if e.root==old.root and (t.startswith('edit') or ot.startswith('edit')):
                    disjoint=False
                    if e.val and old.val and e.val[0]==old.val[0]:
                        x,y=e.val,old.val
                        disjoint=x[2]==y[1] or y[2]==x[1]
                        if x[1][0]=='num' and x[2][0]=='num' and y[1][0]=='num' and y[2][0]=='num':
                            disjoint=x[2][1]<=y[1][1] or y[2][1]<=x[1][1]
                    if not disjoint: raise Error('conflicting loans of '+e.root+' to '+name)
            loans.append((e,t)); cargs.extend([e.c+'.p','(uint32_t)'+e.c+'.n'])
        self.calls[self.current].add(name)
        n=self.new(); self.emit('uint64_t %s = %s(%s);'%(n,'s_'+name,','.join(cargs)))
        return Expr(n)
    def stmts(self,ss,loop=0):
        for s in ss:
            k=s[0]
            if k=='var':
                _,n,pin,a=s
                if n in self.env: raise Error('duplicate local '+n)
                e=self.expr(a)
                if e.t not in ('u64','v2'): raise Error('buffer aliases must be passed as slices')
                c='l_'+n
                if pin:
                    if pin not in ('x9','x10','x11','x12','x13','x14','x15'): raise Error('unsatisfiable register demand '+pin)
                    if e.t!='u64' or pin in self.pins.values(): raise Error('conflicting register demand')
                    if self.calls[self.current]: raise Error('pinned registers cannot cross calls')
                    self.pins[n]=pin; self.emit('register uint64_t %s __asm__("%s") = %s;'%(c,pin,e.c))
                    self.emit('__asm__ volatile("" : "+r"(%s));'%c)
                else: self.emit('%s %s = %s;'%('V' if e.t=='v2' else 'uint64_t',c,e.c))
                self.env[n]=Expr(c,e.t)
            elif k=='set':
                a=s[1]
                if a[0]=='name':
                    if a[1] in self.argnames: raise Error('parameters are immutable')
                    l=self.expr(a)
                    if l.t not in ('u64','v2'): raise Error('invalid assignment')
                elif a[0]=='index':
                    b=self.expr(a[1])
                    if not b.t.startswith('edit'): raise Error('write requires edit buffer')
                    i=self.scalar(self.expr(a[2])); self.guard(i.c+' < '+b.c+'.n')
                    l=Expr(b.c+'.p['+i.c+']')
                else: raise Error('invalid assignment target')
                r=self.expr(s[2])
                if l.t!=r.t: raise Error('assignment type mismatch')
                self.emit(l.c+' = '+r.c+';')
                if a[0]=='name' and a[1] in self.pins: self.emit('__asm__ volatile("" : "+r"(%s));'%l.c)
            elif k=='return': self.emit('return '+self.scalar(self.expr(s[1])).c+';')
            elif k in ('if','while'):
                if k=='while':
                    self.emit('while (1) {'); self.indent+=1
                    for n in self.pins: self.emit('__asm__ volatile("" : "+r"(l_%s));'%n)
                    e=self.scalar(self.expr(s[1])); self.emit('if (!('+e.c+')) break;')
                else:
                    e=self.scalar(self.expr(s[1])); self.emit('if ('+e.c+') {'); self.indent+=1
                old=self.env.copy(); oldpins=self.pins.copy()
                self.stmts(s[2],loop+(k=='while')); self.env=old; self.pins=oldpins
                self.indent-=1; self.emit('}')
                if k=='if' and s[3]:
                    self.emit('else {'); self.indent+=1; self.stmts(s[3],loop)
                    self.env=old; self.pins=oldpins; self.indent-=1; self.emit('}')
            elif k in ('break','continue'):
                if not loop: raise Error(k+' outside loop')
                self.emit(k+';')
            elif k=='expr': self.emit('(void)('+self.expr(s[1]).c+');')
            elif k=='insn': self.insn(s[1],s[2])
            else: raise Error('unknown statement')
    def insn(self,op,aa):
        if op in ('nop','dmb'):
            if aa: raise Error(op+' takes no operands')
            self.emit('__asm__ volatile("%s" ::: "memory");'%('.inst 0xd503201f' if op=='nop' else 'dmb ish')); return
        if op not in ('eor','orr','and','bic','add','sub','adds'): raise Error('unsupported instruction '+op)
        if len(aa)!=(3 if op=='adds' else 2): raise Error('wrong instruction operand count')
        if aa[0][0]!='name' or aa[0][1] in self.argnames: raise Error('instruction destination must be mutable local')
        d=self.scalar(self.expr(aa[0])); r=self.scalar(self.expr(aa[1]))
        if op=='adds':
            if aa[2][0]!='name' or aa[2][1] in self.argnames or aa[2]==aa[0]: raise Error('carry destination must be a distinct local')
            c=self.scalar(self.expr(aa[2]))
            self.emit('__asm__ volatile("adds %%0, %%0, %%2\\ncset %%1, cs" : "+&r"(%s), "=&r"(%s) : "r"(%s) : "cc");'%(d.c,c.c,r.c))
        else: self.emit('__asm__ volatile("%s %%0, %%0, %%1" : "+r"(%s) : "r"(%s));'%(op,d.c,r.c))
    def signature(self,f):
        args=[]
        for n,t in f.args:
            if t=='u64': args.append('uint64_t a_'+n)
            else: args.extend([('const ' if t.startswith('read') else '')+'uint'+t[-2:]+'_t *a_'+n,'uint32_t n_'+n])
        return '__attribute__((noinline,visibility("default"))) uint64_t s_'+f.name+'('+(','.join(args) or 'void')+')'
    def compile(self):
        out=[PRELUDE]
        for f in self.fs: out.append(self.signature(f)+' __asm__("_'+f.name+'");')
        for f in self.fs:
            self.current=f.name; self.lines=[]; self.indent=1; self.env={}; self.pins={}; self.argnames=set()
            if len(set(n for n,t in f.args))!=len(f.args): raise Error('duplicate parameter')
            self.emit('/* checked views; ABI counts are zero extended */')
            for n,t in f.args:
                self.argnames.add(n)
                if t=='u64': self.env[n]=Expr('a_'+n)
                else:
                    c='b_'+n; self.emit('%s %s = {a_%s,n_%s};'%(t,c,n,n)); self.env[n]=Expr(c,t,n,'0',c+'.n')
            self.stmts(f.body)
            # Falling through is a defined checked failure, never C undefined behavior.
            self.emit('return UINT64_MAX;')
            out.append(self.signature(f)+' {\n'+'\n'.join(self.lines)+'\n}')
        def visit(n,path):
            if n in path: raise Error('recursive calls are forbidden: '+' -> '.join(path+[n]))
            for q in self.calls[n]: visit(q,path+[n])
        for n in self.calls: visit(n,[])
        return '\n'.join(out),self.fs
