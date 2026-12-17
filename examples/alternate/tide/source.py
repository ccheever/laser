"""Tide surface grammar, permissions, bounded iteration, register placement."""
import ast
import re
from dataclasses import dataclass
from pathlib import Path
from machine import Error, need, ends, branch, registers


def ident(name):
    need(re.fullmatch("[A-Za-z][A-Za-z_0-9]*", name), f"bad identifier {name!r}")
    return name


def literal(node, kind=int):
    need(isinstance(node, ast.Constant) and type(node.value) is kind, f"expected a literal {kind.__name__}")
    return node.value


def call(node):
    need(isinstance(node, ast.Call) and isinstance(node.func, ast.Name)
         and not node.keywords, "expected a direct call with positional arguments")
    return node.func.id, node.args


def arity(args, n):
    need(len(args)==n, f"expected {n} arguments, got {len(args)}")


def scalar(x):
    need(isinstance(x, str) and x.startswith("x"), "expected scalar")
    return x


def buffer(x):
    need(isinstance(x, Buffer), "expected buffer")
    return x


def value(x):
    need(type(x) is str, "expected value, got buffer")
    return x


@dataclass(frozen=True)
class Buffer:
    base: str
    count: str
    scale: int
    edit: bool


ops = {ast.Add:"add", ast.Sub:"sub", ast.Mult:"mul", ast.BitAnd:"and",
       ast.BitOr:"orr", ast.BitXor:"eor", ast.LShift:"lsl", ast.RShift:"lsr",
       ast.FloorDiv:"udiv", ast.Mod:"rem"}
conditions = {ast.Eq:("eq","ne"), ast.NotEq:("ne","eq"), ast.Lt:("lo","hs"),
              ast.Gt:("hi","ls"), ast.LtE:("ls","hi"), ast.GtE:("hs","lo")}
builtin = {"len","splat","pair","ror","block","rows","backrows","range","reverse","view","entry"}
mask = (1<<64)-1


class Program:
    def __init__(self, path):
        self.path = Path(path)
        self.raw = self.path.read_bytes()
        self.entries, self.helpers, self.used = {}, {}, set()
        module = ast.parse(self.raw.decode("utf-8"), filename=str(path), feature_version=(3,9))
        for fn in module.body:
            need(isinstance(fn,ast.FunctionDef), f"line {fn.lineno}: only function definitions allowed")
            try:
                self.register(fn)
            except Error as e:
                raise Error(f"{path}:{fn.lineno}: {e}") from None
        need(self.entries, "need an @entry")
        self.compiled = [Function(self, fn) for fn in self.entries.values()]
        unused = self.helpers.keys()-self.used
        need(not unused, f"unchecked unused helpers: {sorted(unused)}")

    def register(self, fn):
        name = ident(fn.name)
        need(name not in self.entries and name not in self.helpers and name not in builtin,
             f"duplicate or reserved function {name}")
        a = fn.args
        need(not (a.vararg or a.kwarg or a.kwonlyargs or a.posonlyargs or a.defaults or fn.returns
                  or getattr(fn,"type_params",None)), "only simple positional parameters")
        names = [ident(v.arg) for v in a.args]
        need(len(names)==len(set(names)), "duplicate parameter")
        if fn.decorator_list:
            arity(fn.decorator_list,1)
            kind,args = call(fn.decorator_list[0])
            need(kind=="entry" and len(args) in (1,2), "use @entry(failure[, file])")
            self.entries[name] = fn
        else:
            need(len(fn.body)==1 and isinstance(fn.body[0], ast.Return)
                 and all(v.annotation is None for v in a.args),
                 "helper needs unannotated arguments and a single return expression")
            self.helpers[name] = fn


class Function:
    def __init__(self, program, fn):
        self.program = program
        self.name = fn.name
        self.env = {}               # lexical variables
        self.const = set()          # parameters and loop cursors
        self.fixed = set()          # registers with a persistent local binding
        self.available = {k:set(v) for k,v in registers.items()}
        self.iterations = {}        # cursor register -> (buffer, offset reg, span, base)
        self.loops = []
        self.helpers = []
        self.byte_offsets = {}
        self.events = []            # label or physical instruction
        self.lineno = fn.lineno
        self.serial = 0
        self.reject = "@reject"
        self.can_fail = False
        self.argno = 0
        self.stack = 0
        self.block_names = set()
        try:
            _,args = call(fn.decorator_list[0])
            self.failure = literal(args[0])
            need(0<=self.failure<=mask, "invalid u64 failure code")
            self.lock = None
            if len(args)==2:
                path = literal(args[1],str)
                need(re.fullmatch(r"[A-Za-z0-9_-]+\.lock",path), "use a local NAME.lock")
                self.lock = program.path.parent / path
            self.mark("@entry")
            for arg in fn.args.args:
                self.parameter(arg)
            need(not self.statements(fn.body), "path with no return")
            if self.can_fail:
                self.mark(self.reject)
                self.number(self.failure,"x0")
                self.emit("ret")
            self.blocks, self.lines = self.finish()
        except Error as e:
            trace = " in "+" > ".join(self.helpers) if self.helpers else ""
            raise Error(f"{program.path}:{self.lineno}: {fn.name}{trace}: {e}") from None

    def parameter(self, arg):
        self.lineno = arg.lineno
        need(isinstance(arg.annotation,ast.Name), "need type on entry parameter")
        kind = arg.annotation.id
        if kind in ("u32","u64"):
            r = self.argument(kind=="u32")
        else:
            parts = re.fullmatch(r"(read|edit)(8|16|32|64)",kind)
            need(parts, f"unknown type {kind}")
            scale = ("8","16","32","64").index(parts[2])
            r = Buffer(self.argument(False), self.argument(True), scale, parts[1]=="edit")
        self.const.add(arg.arg)
        self.env[arg.arg] = r

    def argument(self, narrow):
        reg = self.alloc()
        self.fixed.add(reg)
        if self.argno < 8:
            need(reg=="x"+str(self.argno), "argument placement")
            if narrow:
                self.emit("ux",reg,reg)
        else:
            width = 4 if narrow else 8
            self.stack = (self.stack + width - 1) & -width
            self.emit("stack"+str(width),reg,self.stack)
            self.stack += width
        self.argno += 1
        return reg

    def alloc(self, bank="x"):
        pool = self.available[bank]
        need(pool,f"out of {bank} registers, reduce simultaneous locals or nest their scope")
        reg = min(pool,key=lambda r:int(r[1:]))
        pool.remove(reg)
        return reg

    def drop(self, *regs):
        for r in regs:
            if isinstance(r,str) and r not in self.fixed:
                self.available[r[0]].add(r)

    def number(self, n, dest=None):
        need(type(n) is int and 0<=n<=mask, "expected u64 constant")
        r = dest or self.alloc()
        nonzero = [i for i in range(0,64,16) if n >> i & 65535] or [0]
        for j,shift in enumerate(nonzero):
            self.emit("patch" if j else "movi",r, n>>shift & 65535,shift)
        return r

    def label(self):
        self.serial += 1
        return "@"+str(self.serial)

    def release_offsets(self):
        for r in self.byte_offsets.values():
            self.fixed.remove(r)
            self.drop(r)
        self.byte_offsets = {}

    def mark(self, label):
        self.release_offsets()
        self.events.append((label,self.lineno))

    def emit(self, *inst):
        self.events.append((inst,self.lineno))
        if inst[0] in ends:
            self.release_offsets()
        if inst[-1]==self.reject:
            self.can_fail = True

    def finish(self):
        groups,aliases,lines = {},{},{}
        pending = []
        here = None
        for item,line in self.events:
            if isinstance(item,str):
                pending.append(item)
                here = None
                continue
            if here is None:
                # Explicit labels take precedence over generated labels.
                names = [l for l in pending if l[1:] in self.block_names]
                need(len(names)<=1,"two explicit block names at the same address")
                here = names[0] if names else (pending[0] if pending else self.label())
                for label in pending:
                    aliases[label] = here
                pending = []
                groups[here] = []
                lines[here] = line
            groups[here].append(item)
            if item[0] in ends:
                here = None
        for name in self.block_names:
            need("@"+name in groups,"empty block "+name)
        for block in groups.values():
            if block[-1][0] in branch:
                dest = block[-1][-1]
                need(dest in aliases, f"missing target {dest}")
                block[-1] = (*block[-1][:-1],aliases[dest])
        return groups,lines

    def copy(self,d,s):
        need(d[0]==s[0], "assignment changes type")
        if d!=s:
            if s not in self.fixed and self.events:
                last,line = self.events[-1]
                if (isinstance(last,tuple) and len(last)>1 and last[1]==s
                        and last[0] not in ("patch","cmp","cmpi") and last[0] not in ends
                        and not last[0].startswith("st")):
                    self.events[-1] = ((last[0],d,*last[2:]),line)
                    return
            if d.startswith("v"):
                self.emit("vorr",d,s,s)
            else:
                self.emit("mov",d,s)

    def binary(self,op,left,right):
        need(value(left)[0]==value(right)[0], "mixed scalar and vector arithmetic")
        if left.startswith("v"):
            need(op in ("add","sub","and","bic","orr","eor"), f"unsupported vector {op}")
            op = "v"+op
        if op=="rem":
            tmp = self.alloc()
            self.emit("udiv",tmp,left,right)
            self.emit("mul",tmp,tmp,right)
            self.drop(right)
            return self.binary("sub",left,tmp)
        self.drop(left,right)
        result = self.alloc(left[0])
        self.emit(op,result,left,right)
        return result

    def expr(self,node):
        if isinstance(node,ast.Name):
            need(node.id in self.env,f"unresolved {node.id}")
            return self.env[node.id]
        if isinstance(node,ast.Constant):
            return self.number(literal(node))
        if isinstance(node,ast.Subscript):
            return self.access(node.value,node.slice)
        if isinstance(node,ast.UnaryOp):
            a = value(self.expr(node.operand))
            if isinstance(node.op,ast.Invert):
                self.drop(a)
                dst = self.alloc(a[0])
                self.emit("vnot" if a.startswith("v") else "not",dst,a)
                return dst
            if isinstance(node.op,ast.USub):
                return self.binary("sub",self.number(0),scalar(a))
        if isinstance(node,ast.BinOp):
            op = ops.get(type(node.op))
            need(op, "unsupported binary operator")
            left = value(self.expr(node.left))
            rhs = node.right
            if op=="and" and isinstance(rhs,ast.UnaryOp) and isinstance(rhs.op,ast.Invert):
                return self.binary("bic",left,self.expr(rhs.operand))
            if op in ("add","sub") and isinstance(rhs,ast.Constant) and 0<=literal(rhs)<4096:
                self.drop(scalar(left))
                d = self.alloc()
                self.emit(op+"i",d,left,rhs.value)
                return d
            return self.binary(op,left,self.expr(rhs))
        if isinstance(node,ast.Call):
            name,args = call(node)
            if name == "len":
                arity(args,1)
                return buffer(self.expr(args[0])).count
            if name == "pair":
                arity(args,2)
                return self.access(*args,wide=True)
            if name == "splat":
                arity(args,1)
                a = scalar(self.expr(args[0]))
                dst = self.alloc("v")
                self.emit("dup",dst,a)
                self.drop(a)
                return dst
            if name == "ror":
                arity(args,2)
                return self.binary("ror",self.expr(args[0]),self.expr(args[1]))
            need(name in self.program.helpers,f"unknown operation {name}")
            target = self.program.helpers[name]
            arity(args,len(target.args.args))
            actual = [self.expr(x) for x in args]
            need(name not in self.helpers,f"recursive call {name}")
            self.program.used.add(name)
            self.helpers.append(name)
            old = self.env,self.lineno
            pinned = self.fixed.copy()
            self.env = dict(zip([x.arg for x in target.args.args],actual))
            self.fixed.update(v for v in actual if isinstance(v,str))
            self.lineno = target.body[0].lineno
            result = value(self.expr(target.body[0].value))
            self.env,self.lineno = old
            self.fixed.difference_update(v for v in actual if v not in pinned)
            self.drop(*(v for v in actual if v!=result))
            self.helpers.pop()
            return result
        raise Error(f"unsupported expression {type(node).__name__}")

    def proven(self,buf,index,lanes):
        # Match only sums of nonnegative literals and *bound immutable* inputs.
        names,units = [],0
        def collect(node):
            nonlocal units
            if isinstance(node,ast.Name):
                names.append(scalar(self.expr(node)))
            elif isinstance(node,ast.Constant) and 0<=literal(node)<=mask:
                units += node.value
            elif isinstance(node,ast.BinOp) and isinstance(node.op,ast.Add):
                return collect(node.left) and collect(node.right)
            else:
                return False
            return True
        if not collect(index):
            return None
        for cursor, facts in self.iterations.items():
            for source,offset,width,base in facts:
                if (buf==source and units+lanes<=width and
                        sorted(names)==sorted([cursor]+([offset] if offset else []))):
                    if lanes==2:
                        key = (cursor,units)
                        if key not in self.byte_offsets:
                            r = self.alloc()
                            if units and (cursor,0) in self.byte_offsets and units*8<=4095:
                                self.emit("addi",r,self.byte_offsets[cursor,0],units*8)
                            else:
                                if units:
                                    self.emit("addi",r,cursor,units)
                                self.emit("scale",r,r if units else cursor)
                            self.fixed.add(r)
                            self.byte_offsets[key] = r
                        return base,self.byte_offsets[key]
                    at = cursor
                    if units:
                        at = self.alloc()
                        self.emit("addi",at,cursor,units)
                    return base,at
        return None

    def access(self,node,index,src=None,wide=False):
        buf = buffer(self.expr(node))
        if src is not None:
            need(buf.edit,"store needs edit permission")
            wide = src.startswith("v")
        need(not wide or buf.scale==3,"pair requires 64-bit elements")
        match = self.proven(buf,index,2 if wide else 1)
        if match:
            base,at = match
        else:
            base = buf.base
            at = scalar(self.expr(index))
            self.emit("cmp",at,buf.count)
            self.emit("b.hs",self.reject)
            if wide:
                other = self.alloc()
                self.emit("addi",other,at,1)
                self.emit("cmp",other,buf.count)
                self.emit("b.hs",self.reject)
                self.drop(other)
                self.drop(at)
                byte = self.alloc()
                self.emit("scale",byte,at)
                at = byte
        self.drop(at)
        width = "q" if wide else str(1<<buf.scale)
        if src is not None:
            self.emit("st"+width,src,base,at)
            self.drop(src)
        else:
            dst = self.alloc("v" if wide else "x")
            self.emit("ld"+width,dst,base,at)
            return dst

    def jump(self,test,dest,positive):
        if isinstance(test,ast.UnaryOp) and isinstance(test.op,ast.Not):
            return self.jump(test.operand,dest,not positive)
        if isinstance(test,ast.BoolOp):
            same = isinstance(test.op,ast.Or)==positive
            other = dest if same else self.label()
            for operand in test.values[:-1]:
                self.jump(operand,other,same==positive)
            self.jump(test.values[-1],dest,positive)
            if not same:
                self.mark(other)
            return
        if isinstance(test,ast.Compare):
            arity(test.ops,1)
            options = conditions.get(type(test.ops[0]))
            need(options,"unsupported comparison")
            a = scalar(self.expr(test.left))
            rhs = test.comparators[0]
            if isinstance(rhs,ast.Constant) and 0<=literal(rhs)<4096:
                self.emit("cmpi",a,rhs.value)
            else:
                b = scalar(self.expr(rhs))
                self.emit("cmp",a,b)
                self.drop(b)
            self.drop(a)
            self.emit("b."+options[0 if positive else 1],dest)
        else:
            a = scalar(self.expr(test))
            self.emit("cbnz" if positive else "cbz",a,dest)
            self.drop(a)

    def sequence(self,node):
        """Allocate snapshot limits. Return start, stop, stride, direction, cursor facts."""
        name,args = call(node)
        facts = []
        if name in ("range","reverse"):
            need(len(args) in (1,2),"expected [start,] stop")
            start = self.freeze(args[0]) if len(args)==2 else None
            stop = self.freeze(args[-1])
            for buf in self.env.values():
                if isinstance(buf,Buffer) and buf.count==stop:
                    facts.append((buf,None,1,buf.base))
            return start,stop,1,name=="reverse",facts
        need(name in ("rows","backrows") and len(args)>=2,"expected rows(width, buffer, ...)")
        width = literal(args[0])
        need(1<=width<=4095,"width outside 1..4095")
        first = buffer(self.expr(args[1]))
        n = first.count
        facts.append((first,None,width,first.base))
        for item in args[2:]:
            if isinstance(item,ast.Call) and call(item)[0]=="view":
                _,parts = call(item)
                arity(parts,2)
                buf = buffer(self.expr(parts[0]))
                off = scalar(self.expr(parts[1]))
                need(isinstance(parts[1],ast.Name) and parts[1].id in self.const,
                     "view offset must be immutable")
                self.emit("cmp",off,buf.count)
                self.emit("b.hi",self.reject)
                base = self.alloc()
                self.fixed.add(base)
                self.emit("sub",base,buf.count,off)
                self.emit("cmp",n,base)
                self.emit("b.hi",self.reject)
                self.emit("addr",base,buf.base,off,buf.scale)
                facts.append((buf,off,width,base))
            else:
                buf = buffer(self.expr(item))
                self.emit("cmp",n,buf.count)
                self.emit("b.ne",self.reject)
                facts.append((buf,None,width,buf.base))
        if width!=1:
            power = width & (width-1)==0
            rem = self.binary("and" if power else "rem",n,self.number(width-1 if power else width))
            self.emit("cbnz",rem,self.reject)
            self.drop(rem)
        return None,n,width,name=="backrows",facts

    def freeze(self,node):
        v = scalar(self.expr(node))
        if any(v==r and name not in self.const for name,r in self.env.items()):
            clone = self.alloc()
            self.copy(clone,v)
            v = clone
        self.fixed.add(v)
        return v

    def loop(self,node):
        need(isinstance(node.target,ast.Name) and not node.orelse,"loop needs a fresh cursor and no else")
        name = ident(node.target.id)
        need(name not in self.env,"cursor already bound")
        self.release_offsets()
        saved = self.fixed.copy()
        start,stop,width,reverse,facts = self.sequence(node.iter)
        cursor = self.alloc()
        self.fixed.add(cursor)
        self.env[name] = cursor
        self.const.add(name)
        self.iterations[cursor] = facts
        top,step,done = self.label(),self.label(),self.label()
        if start:
            self.emit("cmp",start,stop)
            self.emit("b.hs",done)
        else:
            self.emit("cbz",stop,done)
        if reverse or start:
            self.copy(cursor,stop if reverse else start)
        else:
            self.number(0,cursor)
        self.mark(top)
        if reverse:
            self.emit("subi",cursor,cursor,width)
        self.loops.append((step,done))
        self.statements(node.body)
        self.loops.pop()
        self.mark(step)
        if not reverse:
            self.emit("addi",cursor,cursor,width)
        if reverse and not start:
            self.emit("cbnz",cursor,top)
        else:
            self.emit("cmp",cursor,start if reverse else stop)
            self.emit("b.ne",top)
        self.mark(done)
        del self.env[name], self.iterations[cursor]
        self.const.remove(name)
        allocated = self.fixed-saved
        self.fixed = saved
        self.drop(*allocated)

    def statements(self,body):
        old = set(self.env)
        falls = True
        for node in body:
            self.lineno = node.lineno
            need(falls,"unreachable statement")
            if isinstance(node,ast.Assign):
                arity(node.targets,1)
                dest = node.targets[0]
                result = value(self.expr(node.value))
                if isinstance(dest,ast.Subscript):
                    self.access(dest.value,dest.slice,src=result)
                else:
                    need(isinstance(dest,ast.Name),"expected variable or element")
                    name = ident(dest.id)
                    need(name not in self.const,"immutable binding")
                    if name not in self.env:
                        self.env[name] = self.alloc(result[0]) if result in self.fixed else result
                        self.fixed.add(self.env[name])
                    self.copy(self.env[name],result)
                    self.drop(result)
            elif isinstance(node,ast.AugAssign):
                need(isinstance(node.target,ast.Name) and node.target.id not in self.const,
                     "expected mutable local")
                dest = self.expr(node.target)
                op = ops.get(type(node.op))
                need(op,"unsupported update")
                tmp = self.binary(op,dest,self.expr(node.value))
                self.copy(dest,tmp)
                self.drop(tmp)
            elif isinstance(node,ast.If):
                no,done = self.label(),self.label()
                self.jump(node.test,no,False)
                yes_falls = self.statements(node.body)
                if node.orelse and yes_falls:
                    self.emit("b",done)
                self.mark(no)
                falls = self.statements(node.orelse) or yes_falls
                self.mark(done)
            elif isinstance(node,ast.For):
                self.loop(node)
            elif isinstance(node,ast.Return):
                if isinstance(node.value,ast.Constant):
                    self.number(literal(node.value),"x0")
                else:
                    r = scalar(self.expr(node.value))
                    self.copy("x0",r)
                    self.drop(r)
                self.emit("ret")
                falls = False
            elif isinstance(node,(ast.Break,ast.Continue)):
                need(self.loops,"outside loop")
                self.emit("b",self.loops[-1][isinstance(node,ast.Break)])
                falls = False
            elif isinstance(node,ast.Expr):
                kind,args = call(node.value)
                need(kind=="block","expected block(name)")
                arity(args,1)
                name = ident(literal(args[0],str))
                need(name not in self.block_names and name not in ("entry","reject"),"duplicate block")
                self.mark("@"+name)
                self.block_names.add(name)
            else:
                raise Error(f"unsupported {type(node).__name__}")
        for name in self.env.keys()-old:
            r = self.env.pop(name)
            self.fixed.remove(r)
            self.drop(r)
        return falls
