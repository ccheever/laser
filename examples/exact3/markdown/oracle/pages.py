"""Lower the reachable staged K functions to a resumable instruction stream.

Ordinary inputs use compiled K directly. Beyond a fixed list of ABI loans,
each workspace read/write needs a continuation. Keep the canonical K control
flow, including short circuiting, and replace just those accesses by yields.
The input grammar is the subset produced by widen.py. Unknown nodes fail
generation. Python's AST is used only for parsing, never to evaluate a body.
"""
import ast
import re
import struct
import sys
from pathlib import Path
from widen import wide

OPS = """PUSH BIG LOAD SAVE CALL RETURN JUMP FALSE AND OR NOT GET STORE BYTE LENGTH
ALPHA SCALE INDENT ADD SUB MUL DIV MOD BAND BOR XOR SHL SHR EQ NE LT LE GT GE
WRAP_ADD WRAP_MUL MASK SPACE""".split()
BINARY = dict(zip("Add Sub Mult Div Mod BitAnd BitOr BitXor LShift RShift Eq NotEq Lt LtE Gt GtE FloorDiv MatMult".split(), OPS[18:36]))
BUILTINS = dict(mx_get='GET', mx_store='STORE', mx_scale='SCALE',
                mx_indent='INDENT', mx_capacity='SPACE')

def blob(t):
    return 'b"'+''.join(f'\\x{x:02x}' for x in t)+'"'

def modules():
    src=wide(1).replace('mw_','mx_')+'\n'+wide(1,True)
    # All bank descriptors represent one logical address space.
    src=re.sub(r'(?:, )?(?:edit )?z0:(?: Slice\[u64\])?','',src)
    funcs={}
    for m in re.finditer(r'^(?:pub )?fn (\w+)\((.*?)\) -> \w+:\n((?:\t.*\n)+)',src,re.M):
        args=[a.split(':')[0] for a in m[2].split(', ') if a]
        funcs[m[1]]=args,m[3],m[0]
    constants={n:int(v,0) for n,v in re.findall(r'^const (\w+): u64=(\S+)',src,re.M)}
    return funcs,constants

def parse(body):
    literals=[]
    def keep(m):
        literals.append(m[0])
        return f'__lit{len(literals)-1}'
    lines=[]
    for line in body.splitlines():
        line=re.sub(r'b"(?:\\.|[^"\\])*"',keep,line).split('//')[0].rstrip()
        if not line or line.lstrip().startswith('facets'):continue
        line=re.sub(r'(?<=[(,])(\s*)(?:edit )?\w+: ',r'\1',line)
        line=re.sub(r'(?<=[(,])(\s*)(\w+):(?=[,)])',r'\1\2',line)
        line=re.sub(r'\b(from|is|in|as|class|def|pass|lambda|global|with|del|raise|for)\b',r'kw_\1',line)
        line=re.sub(r'\b(?:let|var) (\w+)(?:: \w+)?=',r'local_\1=',line)
        line=line.replace('else if ','elif ').replace('*%','@').replace('+%','//')
        line=re.sub(r'__lit(\d+)',lambda m:literals[int(m[1])],line)
        lines.append(line)
    return ast.parse('if True:\n'+'\n'.join(lines)).body[0].body

class Compile:
    def __init__(self):
        self.funcs,self.constants=modules()
        self.code=[]
        self.pool=bytearray()
        self.todo=['mp_request']
        self.entries={}
        self.frame={}
        self.calls={}
        self.patches=[]
        self.labels={}
    def emit(self,name,value=0):
        i=len(self.code)
        self.code.append((name,value))
        return i
    def land(self,sites):
        for pc in sites:self.code[pc]=(self.code[pc][0],len(self.code))
    def expr(self,x,env):
        if isinstance(x,ast.Constant):
            v=x.value
            if isinstance(v,bytes):
                pos=len(self.pool)
                self.pool+=struct.pack('<I',len(v))+v
                v=pos
            if v<1<<24:self.emit('PUSH',v)
            else:
                self.emit('BIG',len(self.pool))
                self.pool+=struct.pack('<Q',v)
        elif isinstance(x,ast.Name):
            if x.id.startswith("kw_") and x.id[3:] in env:self.emit("LOAD",env[x.id[3:]])
            elif x.id in env:self.emit('LOAD',env[x.id])
            elif x.id in ('true','false'):self.emit('PUSH',int(x.id=='true'))
            else:self.expr(ast.Constant(self.constants[x.id]),env)
        elif isinstance(x,ast.Attribute) and x.attr=='len':
            if getattr(x.value,'id','')=='MD_ALPHA':self.emit('PUSH',self.alpha_size)
            else:
                self.expr(x.value,env)
                self.emit('LENGTH')
        elif isinstance(x,ast.Subscript):
            self.expr(x.value,env)
            self.expr(x.slice,env)
            self.emit('BYTE')
        elif isinstance(x,ast.Call):
            assert not x.keywords
            for arg in x.args:self.expr(arg,env)
            if isinstance(x.func,ast.Attribute):
                assert x.func.value.id=='MD_ALPHA' and x.func.attr=='read_u32_le'
                self.emit('ALPHA')
                return
            name=x.func.id
            if name=='as_u64':return
            if name=='as_u32':self.emit('MASK')
            elif name in BUILTINS:self.emit(BUILTINS[name])
            else:
                assert len(self.funcs[name][0])==len(x.args),name
                if name not in self.todo:self.todo.append(name)
                self.calls[self.current].add(name)
                self.patches.append((self.emit('CALL'),name))
        elif isinstance(x,ast.BoolOp):
            sites=[]
            for v in x.values[:-1]:
                self.expr(v,env)
                sites.append(self.emit('AND' if isinstance(x.op,ast.And) else 'OR'))
            self.expr(x.values[-1],env)
            self.land(sites)
        elif isinstance(x,ast.UnaryOp) and isinstance(x.op,ast.Not):
            self.expr(x.operand,env)
            self.emit('NOT')
        elif isinstance(x,(ast.BinOp,ast.Compare)):
            if isinstance(x,ast.Compare):
                op,=x.ops
                right,=x.comparators
            else:op,right=x.op,x.right
            self.expr(x.left,env)
            self.expr(right,env)
            self.emit(BINARY[type(op).__name__])
        else:raise ValueError(ast.dump(x))
    def body(self,statements,env,loop=None):
        env=env.copy()
        for stmt in statements:
            if isinstance(stmt,ast.Assign):
                target,=stmt.targets
                self.expr(stmt.value,env)
                name=target.id
                if name.startswith('local_'):
                    name=name[6:]
                    env[name]=self.slot
                    self.slot+=1
                self.emit('SAVE',env[name])
            elif isinstance(stmt,ast.AugAssign):
                self.expr(ast.BinOp(stmt.target,stmt.op,stmt.value),env)
                self.emit('SAVE',env[stmt.target.id])
            elif isinstance(stmt,ast.Return):
                self.expr(stmt.value,env)
                self.emit('RETURN',len(self.funcs[self.current][0]))
            elif isinstance(stmt,ast.If):
                self.expr(stmt.test,env)
                fail=self.emit('FALSE')
                self.body(stmt.body,env,loop)
                if stmt.orelse:
                    done=self.emit('JUMP')
                    self.land([fail])
                    self.body(stmt.orelse,env,loop)
                    self.land([done])
                else:self.land([fail])
            elif isinstance(stmt,ast.While):
                assert not stmt.orelse
                top=len(self.code)
                self.expr(stmt.test,env)
                exits=[self.emit('FALSE')]
                self.body(stmt.body,env,(top,exits))
                self.emit('JUMP',top)
                self.land(exits)
            elif isinstance(stmt,ast.Break):loop[1].append(self.emit('JUMP'))
            elif isinstance(stmt,ast.Continue):self.emit('JUMP',loop[0])
            else:raise ValueError(ast.dump(stmt))
    def lower(self):
        alpha=Path('unicode.lsrk').read_text()
        self.alpha_size=len(ast.literal_eval(alpha.split('=',1)[1].strip()))
        for name in self.todo:
            self.current=name
            args,body,_=self.funcs[name]
            self.calls[name]=set()
            self.entries[name]=len(self.code)
            self.slot=len(args)+2
            try:self.body(parse(body),{a:i for i,a in enumerate(args)})
            except Exception:
                print('in',name,file=sys.stderr)
                raise
            self.frame[name]=self.slot
        # Count the largest simultaneous operand stack from control flow.
        # A call consumes its arguments and eventually leaves one result.
        for site,name in self.patches:
            pc=self.entries[name]
            argc=len(self.funcs[name][0])
            assert pc<65536 and argc<256
            self.code[site]=('CALL',pc|(argc<<16))
        def peak(name):
            start=self.entries[name]
            pending=[(start,0)]
            seen={}
            top=0
            while pending:
                i,n=pending.pop()
                if i in seen:
                    assert n==seen[i]
                    continue
                seen[i]=n
                op,v=self.code[i]
                if op=='RETURN':
                    assert n==1
                    continue
                if op=='JUMP':
                    pending.append((v,n))
                    continue
                if op in ('PUSH','BIG','LOAD','SPACE'):n+=1
                elif op in ('AND','OR'):
                    pending.append((v,n))
                    n-=1
                elif op=='FALSE':
                    n-=1
                    pending.append((v,n))
                elif op=='CALL':n+=1-(v>>16)
                elif op not in ('GET','NOT','ALPHA','LENGTH','INDENT','MASK'):n-=1
                assert n>=0,(name,op,i)
                top=max(top,n)
                pending.append((i+1,n))
            return self.frame[name]+top
        frames={n:peak(n) for n in self.todo}
        from functools import lru_cache
        @lru_cache(None)
        def limit(n):return frames[n]+max((limit(c) for c in self.calls[n]),default=0)
        # A frame reserves its local slots at entry. Store the size separately
        # so absolute branch destinations stay instruction indices.
        code=b''.join(struct.pack('<I',OPS.index(op)|(val<<8)) for op,val in self.code)
        sizes=bytearray(len(self.code))
        for name,pc in self.entries.items():sizes[pc]=self.frame[name]
        yield '// Generated from the staged K call graph by oracle/pages.py --write.'
        yield f'const PG_WORDS: u32={144+limit("mp_request")}'
        for i,name in enumerate(OPS):yield f'const PG_{name}: u32={i}'
        for name,data in [('CODE',code),('DATA',self.pool),('FRAMES',sizes)]:
            yield f'const PG_{name}: Slice[u8]={blob(data)}'
        for n in ['scale','indent']:yield self.funcs['mx_'+n][2].replace('mx_','pg_')
        yield '// Instruction offsets'
        for name,pc in self.entries.items():yield f'// {pc} {name}'

def generate(write=False):
    path=Path('paged/program.lsrk')
    expected='\n'.join(Compile().lower())+'\n'
    if write:path.write_text(expected)
    if path.read_text()!=expected:raise ValueError('stale paged K program')

def joined():
    return '\n'.join(Path(f).read_text() for f in ('unicode.lsrk','paged/program.lsrk','paged/runtime.lsrk'))

if __name__=='__main__':generate(sys.argv[1:]==['--write'])
