#!/usr/bin/env python3
"""Relation: a small checked values-and-views native compiler."""
import ast, os, sys, subprocess, tempfile, pathlib

class Error(Exception): pass
class Buffer:
    def __init__(self, kind, root, start='0', end=None):
        self.kind, self.root, self.start, self.end = kind, root, start, end
    @property
    def width(self): return 32 if self.kind.endswith('32') else 64
    @property
    def edit(self): return self.kind.startswith('edit')

PRELUDE = '''typedef unsigned long long U;
typedef unsigned int W;
typedef U V __attribute__((vector_size(16)));
typedef struct { const U *p; U n; } R64;
typedef struct { U *p; U n; } E64;
typedef struct { const W *p; U n; } R32;
typedef struct { W *p; U n; } E32;
'''
CT = {'read64':'R64','edit64':'E64','read32':'R32','edit32':'E32','u64':'U','vec':'V'}
KINDS = set(CT)-{'vec'}
BUILTINS = {'len','view','splat','vload','vstore','eor','eq64','pin','fence','encoding','range','reverse'}

def name(n):
    if not isinstance(n,ast.Name): raise Error('expected a name')
    return n.id

def sym(n): return ast.dump(n,include_attributes=False)
def cv(n): return '_v_'+n

class Compiler:
    def __init__(self, source):
        try: self.tree=ast.parse(source)
        except SyntaxError as e: raise Error(f'line {e.lineno}: {e.msg}')
        self.funcs={}; self.edges={}; self.serial=0
        for f in self.tree.body:
            if not isinstance(f,ast.FunctionDef): raise Error('only function definitions are allowed at top level')
            if f.name in self.funcs or f.name in BUILTINS or f.name in CT or f.name.startswith('_') or not f.name.isascii(): raise Error('duplicate or reserved function name')
            if f.decorator_list or f.args.defaults or f.args.kw_defaults or f.args.vararg or f.args.kwarg or f.args.posonlyargs or f.args.kwonlyargs: raise Error('decorators and optional arguments are unsupported')
            if not isinstance(f.returns,ast.Name) or f.returns.id!='u64': raise Error('functions must return u64')
            kinds=[]
            for a in f.args.args:
                k=name(a.annotation)
                if k not in KINDS: raise Error('unknown parameter type '+k)
                if a.arg.startswith('_'): raise Error('reserved parameter name')
                kinds.append(k)
            if len(set(a.arg for a in f.args.args))!=len(kinds): raise Error('duplicate parameter')
            self.funcs[f.name]=(f,kinds)
        if not self.funcs: raise Error('no functions')
        for fn,(f,_) in self.funcs.items():
            self.edges[fn]={n.func.id for n in ast.walk(f) if isinstance(n,ast.Call) and isinstance(n.func,ast.Name) and n.func.id in self.funcs}
        def visit(n,path):
            if n in path: raise Error('recursive call cycle: '+' -> '.join(path+[n]))
            for m in self.edges[n]: visit(m,path+[n])
        for n in self.funcs: visit(n,[])
    def fresh(self):
        self.serial+=1; return '_t'+str(self.serial)
    def emit(self,s): self.lines.append('    '*self.ind+s)
    def fail(self,c): self.emit('if ('+c+') return ~0ULL;')
    def sig(self,n):
        f,ks=self.funcs[n]; args=[]
        for a,k in zip(f.args.args,ks):
            if k=='u64': args.append('U '+cv(a.arg))
            else:
                args.extend([('' if k.startswith('edit') else 'const ')+('W' if k.endswith('32') else 'U')+' *_p_'+a.arg,'W _n_'+a.arg])
        return 'U '+n+'('+(', '.join(args) or 'void')+')'
    def compile(self):
        out=[PRELUDE]+['__attribute__((noinline)) '+self.sig(n)+';' for n in self.funcs]
        for n,(f,ks) in self.funcs.items():
            self.fn=n; self.env={}; self.pins={}; self.lines=[]; self.ind=1
            if not f.body or not self.returns(f.body): raise Error(f'{n}: every path must return')
            self.emit('/* Bounds checks return UINT64_MAX and retain prior edits. */')
            for a,k in zip(f.args.args,ks):
                if k=='u64': self.env[a.arg]='u64'
                else:
                    self.env[a.arg]=Buffer(k,a.arg,start=0,end='len:'+a.arg)
                    self.emit(CT[k]+' '+cv(a.arg)+' = {_p_'+a.arg+', _n_'+a.arg+'};')
            self.block(f.body)
            if self.pins and self.edges[n]: raise Error(n+': x9 demand cannot cross a function call')
            out.append('__attribute__((noinline)) '+self.sig(n)+' {\n'+'\n'.join(self.lines)+'\n}')
        return '\n'.join(out)+'\n'
    def returns(self,body):
        for s in body:
            if isinstance(s,ast.Return): return True
            if isinstance(s,ast.If) and self.returns(s.body) and self.returns(s.orelse): return True
        return False
    def scalar(self,n):
        s,t=self.expr(n)
        if t!='u64': raise Error('expected scalar value')
        return s
    def buf(self,n):
        s,t=self.expr(n)
        if not isinstance(t,Buffer): raise Error('expected buffer view')
        return s,t
    def expr(self,n):
        if isinstance(n,ast.Constant) and type(n.value) in (int,bool):
            if not 0<=n.value<=2**64-1: raise Error('integer outside u64')
            return str(int(n.value))+'ULL','u64'
        if isinstance(n,ast.Name):
            if n.id not in self.env: raise Error('unknown value '+n.id)
            return cv(n.id),self.env[n.id]
        if isinstance(n,ast.Subscript):
            b,t=self.buf(n.value); i=self.scalar(n.slice); tmp=self.fresh()
            self.emit('U '+tmp+' = '+i+';'); self.fail(tmp+'>='+b+'.n')
            v=self.fresh(); self.emit('U '+v+' = '+b+'.p['+tmp+'];')
            return v,'u64'
        if isinstance(n,ast.UnaryOp):
            a,t=self.expr(n.operand)
            if isinstance(n.op,ast.Not):
                if t!='u64': raise Error('not needs a scalar')
                return '(!'+a+')','u64'
            if isinstance(n.op,ast.Invert) and t in ('u64','vec'): return '(~'+a+')',t
            if isinstance(n.op,ast.USub) and t=='u64': return '(0ULL-'+a+')',t
            raise Error('unsupported unary operation')
        if isinstance(n,ast.BinOp):
            a,t=self.expr(n.left); b,u=self.expr(n.right)
            if t!=u or t not in ('u64','vec'): raise Error('arithmetic type mismatch')
            ops={ast.Add:'+',ast.Sub:'-',ast.Mult:'*',ast.BitAnd:'&',ast.BitOr:'|',ast.BitXor:'^',ast.LShift:'<<',ast.RShift:'>>',ast.FloorDiv:'/',ast.Mod:'%'}
            op=ops.get(type(n.op))
            if not op: raise Error('unknown arithmetic operation')
            if t=='vec' and op not in ('+','-','*','&','|','^'): raise Error('unsupported SIMD operation')
            if op in ('/','%'):
                tmp=self.fresh(); self.emit('U '+tmp+' = '+b+';'); self.fail(tmp+'==0'); b=tmp
            if op in ('<<','>>'): b='('+b+'&63ULL)'
            return '('+a+op+b+')',t
        if isinstance(n,ast.BoolOp):
            # Eager evaluation deliberately avoids hidden effect/control order.
            vals=[self.scalar(x) for x in n.values]
            return '('+(' && ' if isinstance(n.op,ast.And) else ' || ').join(vals)+')','u64'
        if isinstance(n,ast.Compare):
            if len(n.ops)!=1: raise Error('chained comparison unsupported')
            a=self.scalar(n.left); b=self.scalar(n.comparators[0]); ops={ast.Eq:'==',ast.NotEq:'!=',ast.Lt:'<',ast.LtE:'<=',ast.Gt:'>',ast.GtE:'>='}
            if type(n.ops[0]) not in ops: raise Error('unknown comparison')
            return '('+a+ops[type(n.ops[0])]+b+')','u64'
        if isinstance(n,ast.Call): return self.call(n)
        raise Error('unsupported expression '+type(n).__name__)
    def call(self,n):
        op=name(n.func); args=n.args
        if n.keywords: raise Error('keyword arguments unsupported')
        def arity(k):
            if len(args)!=k: raise Error(op+': expected '+str(k)+' arguments')
        if op=='len':
            arity(1); b,t=self.buf(args[0]); return b+'.n','u64'
        if op=='view':
            arity(3); b,t=self.buf(args[0]); start=self.scalar(args[1]); count=self.scalar(args[2]); s=self.fresh(); c=self.fresh(); v=self.fresh()
            self.emit('U '+s+'='+start+', '+c+'='+count+';'); self.fail(s+'>'+b+'.n || '+c+'>'+b+'.n-'+s)
            self.emit(CT[t.kind]+' '+v+'={'+b+'.p+'+s+', '+c+'};')
            begin=t.start if isinstance(args[1],ast.Constant) and args[1].value==0 else sym(args[1])
            end=sym(ast.BinOp(left=args[1],op=ast.Add(),right=args[2]))
            if isinstance(t.start,int) and isinstance(args[1],ast.Constant) and isinstance(args[2],ast.Constant):
                begin=t.start+int(args[1].value); end=begin+int(args[2].value)
            return v,Buffer(t.kind,t.root,begin,end)
        if op=='splat':
            arity(1); a=self.scalar(args[0]); return '((V){'+a+','+a+'})','vec'
        if op=='vload':
            arity(2); b,t=self.buf(args[0]); i=self.scalar(args[1]); ix=self.fresh(); v=self.fresh()
            if t.width!=64: raise Error('vload needs 64 bit elements')
            self.emit('U '+ix+'='+i+';'); self.fail(ix+'>'+b+'.n || '+b+'.n-'+ix+'<2')
            self.emit('V '+v+'={'+b+'.p['+ix+'],'+b+'.p['+ix+'+1]};'); return v,'vec'
        if op=='eor':
            arity(2); a=self.scalar(args[0]); b=self.scalar(args[1]); v=self.fresh()
            self.emit('U '+v+'; __asm__ volatile("eor %0, %1, %2" : "=r"('+v+') : "r"('+a+'), "r"('+b+'));')
            return v,'u64'
        if op=='eq64':
            arity(2); a=self.scalar(args[0]); b=self.scalar(args[1]); v=self.fresh()
            self.emit('U '+v+'; __asm__ volatile("cmp %1, %2\\n\\tcset %0, eq" : "=r"('+v+') : "r"('+a+'), "r"('+b+') : "cc");')
            return v,'u64'
        if op in self.funcs:
            f,ks=self.funcs[op]; arity(len(ks)); actual=[]; loans=[]
            for a,k in zip(args,ks):
                if k=='u64': actual.append(self.scalar(a)); continue
                b,t=self.buf(a)
                if t.width!=(32 if k.endswith('32') else 64) or (k.startswith('edit') and not t.edit): raise Error(op+': incompatible buffer access')
                for other,edit in loans:
                    if t.root==other.root and (edit or k.startswith('edit')):
                        disjoint=isinstance(t.start,int) and isinstance(t.end,int) and isinstance(other.start,int) and isinstance(other.end,int) and (t.end<=other.start or other.end<=t.start)
                        if not disjoint: raise Error(op+': conflicting loans of '+t.root)
                loans.append((t,k.startswith('edit'))); actual.extend([b+'.p','(W)'+b+'.n'])
            tmp=self.fresh(); self.emit('U '+tmp+'='+op+'('+','.join(actual)+');'); return tmp,'u64'
        raise Error('unknown operation '+op)
    def block(self,body):
        for s in body:
            try: self.stmt(s)
            except Error as e: raise Error(f'{self.fn}, line {s.lineno}: {e}')
    def stmt(self,s):
        if isinstance(s,ast.Return): self.emit('return '+self.scalar(s.value)+';'); return
        if isinstance(s,ast.Assign):
            if len(s.targets)!=1: raise Error('one assignment target required')
            target=s.targets[0]
            if isinstance(target,ast.Subscript):
                b,t=self.buf(target.value)
                if not t.edit: raise Error('cannot edit a read view')
                i=self.scalar(target.slice); v=self.scalar(s.value); ix=self.fresh(); val=self.fresh()
                self.emit('U '+ix+'='+i+', '+val+'='+v+';'); self.fail(ix+'>='+b+'.n')
                self.emit(b+'.p['+ix+']='+val+';'); return
            dest=name(target)
            if dest.startswith('_') or dest in self.funcs or dest in KINDS: raise Error('reserved binding '+dest)
            pin=isinstance(s.value,ast.Call) and isinstance(s.value.func,ast.Name) and s.value.func.id=='pin'
            if pin:
                if s.value.keywords or len(s.value.args)!=2 or not isinstance(s.value.args[0],ast.Constant) or s.value.args[0].value!='x9': raise Error('only the x9 pin demand is supported')
                if dest in self.env or self.pins: raise Error('pin requires a fresh name and exclusive x9')
                value,t=self.expr(s.value.args[1])
                if t!='u64': raise Error('pin needs u64')
                self.env[dest]=t; self.pins[dest]='x9'
                self.emit('register U '+cv(dest)+' __asm__("x9") = '+value+';')
            else:
                value,t=self.expr(s.value)
                if dest in self.env:
                    old=self.env[dest]
                    if isinstance(old,Buffer) or isinstance(t,Buffer) or old!=t: raise Error('binding cannot change type or rebind a view')
                    self.emit(cv(dest)+'='+value+';')
                else:
                    self.env[dest]=t; self.emit(CT[t.kind]+' '+cv(dest)+'='+value+';' if isinstance(t,Buffer) else CT[t]+' '+cv(dest)+'='+value+';')
            if dest in self.pins: self.emit('__asm__ volatile("" : "+r"('+cv(dest)+'));')
            return
        if isinstance(s,ast.If):
            cond=self.scalar(s.test); outer=dict(self.env)
            self.emit('if ('+cond+') {'); self.ind+=1; self.block(s.body); self.ind-=1; self.env=dict(outer); self.emit('} else {'); self.ind+=1; self.block(s.orelse); self.ind-=1; self.env=outer; self.emit('}'); return
        if isinstance(s,ast.For):
            if s.orelse or not isinstance(s.iter,ast.Call) or s.iter.keywords or name(s.iter.func) not in ('range','reverse') or len(s.iter.args) not in (2,3): raise Error('use range(start, stop, constant_step) or reverse(...)')
            dest=name(s.target)
            if dest in self.env or dest.startswith('_'): raise Error('loop index must be fresh')
            args=s.iter.args; lo=self.scalar(args[0]); hi=self.scalar(args[1]); step=1
            if len(args)==3:
                if not isinstance(args[2],ast.Constant) or type(args[2].value)!=int or not 0<args[2].value<2**32: raise Error('loop step must be positive constant below 2^32')
                step=args[2].value
            a=self.fresh(); b=self.fresh(); count=self.fresh(); it=self.fresh(); outer=dict(self.env)
            self.emit('{'); self.ind+=1; self.emit('U '+a+'='+lo+', '+b+'='+hi+';')
            self.emit('U '+count+'='+b+'>'+a+' ? ('+b+'-'+a+'-1)/'+str(step)+'+1 : 0;')
            rev=name(s.iter.func)=='reverse'
            self.emit('for (U '+it+'=0; '+it+'<'+count+'; ++'+it+') {'); self.ind+=1
            idx='('+count+'-1-'+it+')' if rev else it
            self.emit('U '+cv(dest)+'='+a+'+'+idx+'*'+str(step)+';'); self.env[dest]='u64'; self.block(s.body)
            self.ind-=1; self.emit('}'); self.ind-=1; self.emit('}'); self.env=outer; return
        if isinstance(s,ast.Expr) and isinstance(s.value,ast.Call):
            c=s.value; op=name(c.func)
            if c.keywords: raise Error('keyword arguments unsupported')
            if op=='vstore':
                if len(c.args)!=3: raise Error('vstore needs three arguments')
                b,t=self.buf(c.args[0]); i=self.scalar(c.args[1]); v,vt=self.expr(c.args[2]); ix=self.fresh(); val=self.fresh()
                if not t.edit or t.width!=64 or vt!='vec': raise Error('vstore needs edit64 and vector')
                self.emit('U '+ix+'='+i+'; V '+val+'='+v+';'); self.fail(ix+'>'+b+'.n || '+b+'.n-'+ix+'<2')
                self.emit(b+'.p['+ix+']='+val+'[0]; '+b+'.p['+ix+'+1]='+val+'[1];'); return
            if op=='fence' and not c.args and not c.keywords: self.emit('__asm__ volatile("dmb ish" ::: "memory");'); return
            if op=='encoding' and len(c.args)==1 and isinstance(c.args[0],ast.Constant) and c.args[0].value==0xd503201f:
                self.emit('__asm__ volatile(".inst 0xd503201f");'); return
            self.expr(c); return
        raise Error('unsupported statement '+type(s).__name__)

def generate(source): return Compiler(source).compile()
def build(src,out):
    source=pathlib.Path(src).read_text(); c=generate(source)
    with tempfile.TemporaryDirectory(prefix='relation-') as tmp:
        p=pathlib.Path(tmp)/'program.c'; p.write_text(c)
        result=subprocess.run(['clang','-target','arm64-apple-macos11','-O3','-std=c11','-ffreestanding','-fno-builtin','-fno-stack-protector','-fno-unwind-tables','-fno-asynchronous-unwind-tables','-c',str(p),'-o',str(out)],capture_output=True,text=True)
        if result.returncode: raise Error('native lowering failed:\n'+result.stderr)
if __name__=='__main__':
    try:
        if len(sys.argv)!=3: raise Error('usage: python3 -B build.py source.src /absolute/output.o')
        build(sys.argv[1],sys.argv[2])
    except (Error,OSError) as e: print('relation: '+str(e),file=sys.stderr); sys.exit(1)
