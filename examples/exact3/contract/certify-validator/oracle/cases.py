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
print(r'{"wire":"VarDomain"}')
# Each check isolates a distinct bound refinement from the audit.
for bounds,inequalities,lhs in [
    ([-3,5],[(2,-1)],[-3,-1]),
    ([0,3],[(-1,-2),(-1,-1)],[2,3]),
    ([0,3],[(-1,-4)],[1,1]),
    ([0,3],[(0,1)],[0,2]),
    ([0,3],[(-2**127,-1)],[1,3]),
    (None,[(2,5),(-1,-1)],[1,2]),
    (None,[(2,5),(-1,-1)],[2,2]),
]:
    arith(check(lhs=lhs,rhs_var=None,out=[-safe,safe]),domains=[domain('a',bounds)],
          base_ineqs=[iq(b,('a',c)) for c,b in inequalities])
seq=['ob','ir','cl',8,1,[['a',True,True,[1,3]]],[[[['a',1]],3]],[],[],[],
     dict(SafeArith=[[list(check({'Add':None},rhs_var=None).values())],dict(FrameOnlyWrites=[['x'],['y']])])]
wire('Certificate',seq)
print(json.dumps(seq,separators=(',',':')))
emit(frame(),obligation='x',wire='VarDomain',value=domain('n'))
emit(frame(),obligation='x',extra=[{'key':'\udc01'}])
for t,record in [('VarDomain',domain('n')),('LinearIneq',iq(2,('a',1))),('SafeArithCheck',check())]:
    for k in record:
        wire(t,record|{k:{}})
        wire(t,{key:val for key,val in record.items() if key!=k})
    wire(t,list(record.values())[:-1])
    wire(t,[*record.values(),None])
for v in [dict(Equality=['a']),dict(BoolContradiction=[]),dict(SafeArith=[]),dict(CaseSplit=[{},[]]),
          dict(Farkas=[[-1,0]]),dict(Farkas=[[0,-1]]),dict(FrameOnlyWrites=[['a'],[2]])]:
    wire('CertNode',v)
for op in [{'Add':1},{'Sub':[]},{'MulConst':None},{'Other':None},'MulConst']:
    wire('ArithOp',op)
for a,b in [('true','true'),('wrong','false'),('false','false'),('false','true')]:
    emit(split(boolean_rule,[a,frame()],[b,frame()]))
order=dict(IntOrder=['a','b'])
for a,b in [('lt','lt'),('ge','lt'),('ge','ge')]:
    emit(split(order,[a,frame()],[b,frame()]))
emit(split(boolean_rule,['true',dict(BoolContradiction='y')],['false',frame()]),base_bools=[['y',False]])
emit(split(boolean_rule,['true',eq],['false',frame()]),base_neqs=[['a','b']])
emit(split(order,['lt',split(boolean_rule,['true',dict(Farkas=[[0,1]])],['false',frame()])],['ge',frame()]))
for n in [2**32-1,2**32,2**64-1]: farkas([[n,1]],rows)
for var in ['a','b']:
    emit(split(order,['lt',dict(Farkas=[[0,1],[1,1]])],['ge',frame()]),
         base_ineqs=[iq(0,(var,max128 if var=='a' else -max128-1))])
farkas([[0,1]],[iq(-1,('b',1))])
arith(check(rhs_var='missing'))
arith(check(rhs_var=None),domains=[domain('a',[1,6])],base_ineqs=[iq(3,('b',1))])
arith(check(),base_ineqs=[iq(-3,('a',-1))],domains=[domain('a',[1,3]),domain('b')])
wire('LinearIneq',dict(terms=[['a',1,2]],rhs=1))
wire('SplitRule',dict(EnumTag=['a',1]))
wire('SplitRule',dict(Unknown=['a',[]]))
emit(frame(),domains=[{}])
wire('CertNode',dict(SafeArith=[[check(),check()],frame()]))
print(r'{"wire":"VarDomain","value":{"name":"x","name":"y","proven_finite":true,"proven_integral":true}}')
print(r'{"wire":"CertNode","value":{"FrameOnlyWrites":{"allowed":[],"allowed":[],"writes":[]}}}')
print('{"wire":"SafeArithCheck","value":'+json.dumps(check())[:-1]+',"out":[0,1]}}')
print('{"base_bools":[],"base_bools":[],"obligation":"o","ir_digest":"i","claim_digest":"c","checker_version":1,"step_limit":1,"domains":[],"base_ineqs":[],"base_eqs":[],"base_neqs":[],"root":{"Farkas":[]}}')
wire('ArithOp',dict(MulConst=0.25))
arith(check(lhs=[-3,-1],rhs_var=None,out=[-safe,safe]),domains=[domain('a',[-3,5])],base_ineqs=[iq(-2,('a',2))])
emit(frame(),obligation='\b\f\r\n\t"\\')
arith(check(lhs=[-3,-2],rhs_var=None,out=[-safe,safe]),domains=[domain('a',[-3,5])],base_ineqs=[iq(-2,('a',2))])
# The order and boolean branches must never synthesize an EnumTag edge.
emit(split(order,['lt',dict(Equality=['a',''])],['ge',frame()]),base_neqs=[['a','']])
# The end of base_ineqs is the end of this document. The next node is
# outside the list and may contain unrelated caller scratch on a retry.
arith(check(),base_ineqs=[iq(0,('x',1))])
# The signed zero must reach validate through a complete certificate.
payload=dict(obligation='ob',ir_digest='ir',claim_digest='claim',step_limit=1,
             checker_version=1,domains=[],base_ineqs=[iq(0)],base_bools=[],
             base_eqs=[],base_neqs=[],root=frame())
raw=json.dumps(payload,separators=(',',':'))
print(raw.replace('"rhs":0','"rhs":-0'))
for n in [127,128,220]:
    print(raw[:-1]+',"unknown":'+'['*n+'0'+']'*n+'}')
for val in ['1e400','"\\ud801"','{"a":1,"a":false}']:
    print(raw[:-1]+',"wire":'+val+'}')
emit(split(boolean_rule,['true',frame()],['false',boolean]),base_bools=[['x',True]])
emit(split(dict(IntOrder=['a','bad']),['lt',frame()],['ge',frame()]))
emit(eq,base_neqs=[['a','b']],base_eqs=[['a','b']])
emit(eq,base_neqs=[],base_eqs=[['a','b']])
emit(eq,base_neqs=[['a','c']],base_eqs=[['a','b']])
# The outer request is a map of borrowed raw payloads. Its keys must decode.
print(r'{"wire":"bogus","wire":"ArithOp","value":"Add"}')
print(r'{"wire":"ArithOp","value":"Add","value":"Sub"}')
print(r'{"wire":"ArithOp","value":"Add","\ud800":null}')
print(r'{"wire":"Arith\u004fp","value":"Sub"}')
print(r'{"wire":"VarDomain","value":{"name":"a","proven_finite":true,"proven_integral":false,"unknown":{"\ud800":"\ud801"}}}')
print(r'{"wire":"ArithOp","value":{"\u0041dd":null}}')
# G1 and G2. Positional flags differ and only null encodes a unit payload.
wire('VarDomain',['n',True,False,None])
wire('ArithOp',{'Add':False})
# G3. The RawValue decoder starts counting inside the envelope.
node=frame()
for level in range(1,64):
    node=dict(SafeArith=[[],node])
    if level>=62:wire('CertNode',node)
