import json, random
rng=random.Random(119603)
max128=2**127-1
safe=2**53-1

def domain(name,bounds=None,finite=True,integral=True):
    return dict(name=name,proven_finite=finite,proven_integral=integral,bounds=bounds)

def iq(rhs,*terms):return dict(terms=terms,rhs=rhs)
def frame(writes=['ok']):return dict(FrameOnlyWrites=dict(allowed=['ok','b'],writes=writes))
def emit(root,**kw):
    c=dict(obligation='proof "α"',ir_digest='ir',claim_digest='claim',step_limit=100,
           checker_version=1,domains=[domain('a'),domain('b')],base_ineqs=[],base_bools=[],
           base_eqs=[],base_neqs=[],root=root)
    print(json.dumps(c|kw,separators=(',',':')))
def split(rule,*branches):return dict(CaseSplit=[rule,branches])
def farkas(weights,rows,**kw):emit(dict(Farkas=weights),base_ineqs=rows,**kw)
def check(op='Add',lhs=[1,3],rhs=[-2,4],out=[-1,7],rhs_var='b',lhs_var='a'):
    return dict(op=op,lhs_var=lhs_var,rhs_var=rhs_var,lhs=lhs,rhs=rhs,out=out)
def arith(*checks,**kw):emit(dict(SafeArith=[checks,frame()]),**kw)

rows=[iq(2,('a',1)),iq(-3,('a',-1))]
farkas([[0,1],[1,1]],rows)
for bad in [dict(ir_digest=''),dict(step_limit=0),dict(claim_digest=''),dict(domains=[domain('a',[2,1])]),dict(domains=[domain('a',[-safe,safe+1])])]:
    emit(frame(),**bad)
emit(frame())
emit(frame(['ok','c']))
for w in [[],[[0,0]],[[1,1]],[[2,1]],[[0,2**128-1]],[[0,max128+1]]]:
    farkas(w,rows)
for c in [max128,-max128-1,2**94,-7,0]:
    farkas([[0,2]],[iq(-1,('a',c))])
    farkas([[0,2]],[iq(c)])
    farkas([[0,1],[0,1]],[iq(-1,('a',c))])
    farkas([[0,1],[0,1]],[iq(c)])
farkas([[0,1]],rows,domains=[])
farkas([[0,1]],rows,domains=[domain('a',integral=False)])
farkas([[0,1]],[iq(-max128-1)])
eq=dict(Equality=['a','b'])
edges=[['b','c'],['a','c'],['c','a']]
for eqs,neqs in [(edges,[['b','a']]),(edges,[]),([],[['a','b']])]:
    emit(eq,base_eqs=eqs,base_neqs=neqs)
emit(eq,base_eqs=edges,base_neqs=[['a','b']],domains=[domain('a'),domain('a',finite=False)])
boolean=dict(BoolContradiction='x')
for bs in [[],[['x',False]],[['x',False],['x',True]]]:emit(boolean,base_bools=bs)
for op in ['Add','Sub',dict(MulConst=-2),dict(MulConst=max128),dict(MulConst=-max128-1)]:
    arith(check(op))
    arith(check(op,out=[-safe,safe]))
arith(check(out=[-safe,safe+1]))
arith(check(lhs=[4,2]))
arith(check(lhs_var='other'))
arith(check(rhs_var=None),domains=[domain('a',[-5,3])])
arith(check(),base_ineqs=rows)
arith(check(),base_ineqs=[iq(7,('a',2)),iq(-1,('a',-2))])
arith(check(),base_ineqs=[iq(9,('a',2)),iq(-1,('a',-2))])
arith(check(),check(lhs_var='bad'))
arith(check(),step_limit=1)
boolean_rule=dict(Bool='x')
for limit in [1,2,3]:
    emit(split(boolean_rule,['true',boolean],['false',frame()]),base_bools=[['x',False]],step_limit=limit)
emit(split(boolean_rule,['true',frame()],['false',boolean]))
emit(split(boolean_rule,['true',frame()]))
emit(split(dict(EnumTag=['a',[]]),['v',frame()]))
emit(split(dict(EnumTag=['a',['blue']]),['blue',dict(Equality=['a','tag::blue'])],['other',frame()]),base_neqs=[['tag::blue','a']])
emit(split(dict(EnumTag=['a',['blue','red']]),['blue',frame()]))
for a in ['a','bad']:
    emit(split(dict(IntOrder=[a,'b']),['lt',frame()],['ge',frame()]))
emit(split(dict(IntOrder=['a','b']),['lt',dict(Farkas=[[0,1],[1,1]])],['ge',frame()]),base_ineqs=[iq(0,('b',1),('a',-1))])
for i in range(32):
    v=rng.randint(-max128,max128)
    w=rng.choice([0,1,2,2**64,2**127-1])
    farkas([[0,w],[1,w]],[iq(0,('a',v)),iq(-1,('a',-v))])
    k=rng.randint(-1000000,1000000)
    arith(check(dict(MulConst=k),out=[-safe,safe] if i%2 else [0,1]))
emit(split(boolean_rule,['true',split(dict(Bool='y'),['true',frame()],['false',frame()])],['false',frame()]))
emit(split(boolean_rule,['true',split(dict(Bool='y'),['true',frame()],['false',frame()])],['false',frame(['no'])]))
for ty,v in [
    ('Certificate',dict(step_limit=1,claim_digest='',ir_digest='ir',obligation='x',domains=[dict(name='x',proven_integral=False,proven_finite=True)],checker_version=0,base_eqs=[],base_neqs=[],base_ineqs=rows,base_bools=[],root=split(boolean_rule,['true',dict(SafeArith=[[check()],frame()])],['false',eq]))),
    ('CertNode',dict(Farkas=[[0,2**128-1]])),('ArithOp',dict(MulConst=-max128-1)),
    ('LinearIneq',iq(max128,('x',-max128))),('SplitRule',dict(IntOrder=['x','y'])),
    ('SafeArithCheck',check()),('VarDomain',domain('n')),('CertNode',dict(Farkas=[[0,2**128]])),
    ('VarDomain',{}),('ArithOp',dict(MulConst=max128+1))]:
    print(json.dumps(dict(wire=ty,value=v),separators=(',',':')))
# The high limb decides both which bit to subtract and the final bound.
arith(check(),domains=[domain('a',[1,10]),domain('b')],base_ineqs=[iq(4*2**65,('a',2**65))])
arith(check(),domains=[domain('a',[1,10]),domain('b')],base_ineqs=[iq(3*2**65,('a',2**65))])
farkas([[0,1],[1,1]],[iq(-1,('a',-2**64)),iq(0,('a',2**64))])
farkas([[0,1]],[iq(2**90+234567)])
arith(check(dict(MulConst=max128),lhs=[2,3]))
# Raw syntax matters for duplicate keys, -0, escapes and leading zeroes.
def wire(ty,v):
    print(json.dumps(dict(wire=ty,value=v),separators=(',',':')))
print(r'{"wire":"ArithOp","value":{"MulConst":-0}}')
print(r'{"wire":"LinearIneq","value":{"terms":[["a",-0]],"rhs":-0}}')
wire('VarDomain',['n',True,True,None])
wire('LinearIneq',[[['a',1]],3])
wire('SafeArithCheck',list(check().values()))
wire('CertNode',dict(FrameOnlyWrites=[['a'],['a']]))
for op in ['Add','Sub']:
    wire('ArithOp',{op:None})
    arith(check({op:None}))
print(r'{"wire":"VarDomain","value":{"name":"n","proven_finite":true,"proven_integral":true,"bounds":null,"x":"\ud800"}}')
print(r'{"wire":"VarDomain","value":{"name":"\ud800","proven_finite":true,"proven_integral":true}}')
emit(frame(),obligation='ob',wire='unknown')
for n in [60,61,62,63,64]:
    node=frame()
    for _ in range(n):node=dict(SafeArith=[[],node])
    emit(node,obligation='ob')
emit(frame(),obligation='\x01\x0f\x1a\u2028\u0085')
emit(dict(Equality=['a','a']),base_neqs=[['a','a']])
emit(frame(),checker_version=2**32)
emit(frame(),checker_version=2**32-1)
print(r'{"wire":"LinearIneq","value":{"terms":[],"rhs":1,"rhs":2}}')
print(r'{"wire":"LinearIneq","value":{"terms":[],"rhs":01}}')
