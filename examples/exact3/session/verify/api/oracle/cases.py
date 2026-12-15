import json,random
seen=set()
def emit(r):
    line=json.dumps(r,separators=(',',':'))
    if line not in seen: print(line)
    seen.add(line)
facts='no-runtime-error termination urls reachability controls requests single-results'.split()
scopes='hostless web ios android desktop game'.split()
names='contract-termination contract-effect-footprint-frame contract-certify-validator contract-validate-vm-lowering'.split()
def walk(merge='path',**kw):
 w=dict(roots=['/'],depth=2,budget=10,states=3,deepest=2,events=4,cut=0,merge=merge,varied=[],fixed=[],elapsed_ms=1)
 return w|kw
def receipt(v='uuuuuuu',facts=facts,w=walk(),**kw):
 claims=[]
 for i,f in enumerate(facts):
  c=dict(fact=f,detail='')
  tag=v[min(i,len(v)-1)]
  if tag=='u':c.update(verdict='unknown',obligation='an obligation')
  else:
   c.update(verdict='held',evidence=dict(kind='of',walk=w))
   if tag=='f':c.update(verdict='false',counterexample=replay)
  claims.append(c)
 return dict(op='receipt',app='app',claims=claims,world=[])|kw
replay=dict(inputs=['open /'],recorded=['open /'],walk=1,session=1,checkpoint='1.00')
def checks(r,*_):
 return [(r,), (r|dict(exit=True),)]
false=receipt('uuuufuu',w=walk('key'))
false['claims'][4]['detail']='x'
rc={'replay':[(dict(op='replay',**(replay|dict(walk=7,session=7))),dict(inputs=['open /'],checkpoint='1.00')),(replay|dict(op='replay',walk=7,session=8),'does not replay',1)],
'once':[(receipt(),'7 unknown',1),(receipt(facts=facts[1:]),'0 claims of `no-runtime-error`',1),(receipt(facts=facts+['controls']),'2 claims of `controls`',1)],
'false':checks(false,0,1,6)+[(false|dict(display=True),'controls: false, tested (',1)],
'honest':checks(receipt('h'),7,0,0)+checks(receipt('uh'),6,0,1)+checks(receipt('fh'),6,1,0)}
q=[]
for v,h,f,u in [('h',7,0,0),('uh',6,0,1),('fh',6,1,0),('fuh',5,1,1)]:
 r=receipt(v,w=walk(depth=8,states=2,budget=100,deepest=1,events=2),world=['hostless'])
 for c in r['claims']:
  c['detail']='checked'
  if c['verdict']=='false':
   c['counterexample']=dict(inputs=['press a'],recorded=['press a'],walk=1,session=1,checkpoint='cp1')
   c['evidence']['kind']='tested'
  if c['verdict']=='unknown':c['obligation']='fold runtime absent' if not f else 'unbounded loop'
 q+=checks(r,h,f,u)
defer=[dict(scope=s,check=c+'-accessibility',reason='deferred to exact verify --mobile') for s,c in [('ios','simulator'),('android','talkback')]]
shop=receipt('h',w=walk(depth=4,budget=100,states=5,events=5,varied=['changed-states'],fixed=['default-prefs'],elapsed_ms=120),scope='web',world=['changed-only'],app='apps/shop',deferred_obligations=defer)
for c in shop['claims']:c['detail']='ok'
pin='0xdeadbeef'
legs=[dict(arch=a,digest=pin) for a in ('aarch64-apple-darwin','x86_64-apple-darwin','wasm32-unknown-unknown')]
game=dict(op='game',app='apps/chronobounce',pin=pin,legs=legs,scope='game',deferred_obligations=[dict(scope='game',check='physical-device-frame-pacing',reason='async hourly device lane')])
missing=dict(op='game',app='apps/plant-life',pin=pin,legs=[legs[0],dict(arch=legs[2]['arch'],reason='wasm target not built')],scope='game')
diverged=missing|dict(legs=[legs[0],legs[1]|dict(digest='0xbadc0ffe')])
unavailable=dict(op='unavailable',app='apps/notes',scope='android',reason='no booted Android emulator or attached ADB device')
sc={'missing_android':checks(unavailable,0,0,7),'changed':checks(shop,7,0,0)+[(shop,json.dumps(defer),1)],'game':checks(game,10,0,0)+checks(missing,8,0,1)+checks(diverged,8,1,0)}
emit(shop)
for merge,cut,deg in [('path',0,[]),('path',1,[]),('key',0,[]),('exact-state',0,[]),('exact-state',1,[]),('exact-state',0,['opaque: seeded'])]:
    emit(dict(op='evidence',value=dict(kind='of',walk=walk(merge,cut=cut,exact_degraded=deg))))
emit(dict(op='evidence',value=dict(kind='checked',walk=dict(validator=names[0]))))
emit(shop)
for rows in [*sc.values(),*rc.values(),q]:
    for row in rows:
        emit(row[0])

rng=random.Random(1196)
for i in range(2):
    w=walk(rng.choice(['path','key','exact-state']),exact_degraded=rng.choice([[],['opaque','device']]),cut=rng.choice([0,2**64-1]),elapsed_ms=rng.getrandbits(64),roots=['🌎','a\nb'])
    r=receipt(''.join(rng.choices('huf',k=7)),w=w,scope=rng.choice(scopes))
    rng.shuffle(r['claims'])
    c=r['claims'][0]|dict(fact='custom',assumes=['a'],assuming=['b','c'])
    if c['verdict']!='unknown' and i%2:c['evidence']=dict(kind='checked',walk=dict(validator=rng.choice(names)))
    if c['verdict']=='false':c['counterexample']=replay|dict(test=dict(source='test',inputs=['open /'],checkpoint='1.00'))
    r['properties']=[c]
    for display in (False,True):
        emit(r|dict(display=display))
        emit(dict(op='claim',value=c,display=display))
        emit(dict(op='walk',value=w,display=display))
    emit(dict(op='evidence',value=dict(kind='of',walk=w)))
    emit(dict(op='game',app='g',pin=pin,legs=[dict(arch='test',digest=rng.choice([None,pin,'other'])) for _ in range(i%5)],display=i%2==0))
for s in scopes: emit(unavailable|dict(scope=s))
for t in [None,0,2**64-1]:emit(dict(op='invocation',seed=t,all=True))
for i in (0,1,2**64-1):
    emit(replay|dict(op='replay',session=i))
    for j in (0,1):
        emit(dict(op='replay',inputs=['a'],recorded=['a'],first=i,again=j,checkpoint='ok'))
        emit(replay|dict(op='replay',test=dict(inputs=['open /'],source='assert',checkpoint=str(j))))
emit(dict(op='invocation',pseudo_locale=True))
# S1 and S2. Build claims before validating the fact inventory.
nested=dict(fact='custom',detail='',verdict='false',evidence=dict(kind='checked',walk=dict(validator=names[0])),
            counterexample=replay|dict(recorded=[],test=dict(source='test',inputs=['open /'],checkpoint='1.00')),
            assumes=[],assuming=['b','c'])
for bad in [nested, nested|dict(counterexample=replay|dict(session=2)),
            nested|dict(counterexample=dict(inputs=[],recorded=[],walk=4294967295,session=1,checkpoint='')),
            nested|dict(counterexample=dict(inputs=['a'],recorded=['b'],first=True,again=True,checkpoint=''))]:
    for display in [True,False]:
        emit(dict(op='claim',value=bad,display=display))
        emit(receipt(properties=[bad],display=display))
        r=receipt(display=display)
        r['claims'][2]=bad|dict(fact='termination')
        emit(r)
        emit(r|dict(claims=r['claims'][1:]))
emit(dict(op='walk',value=walk(roots=['\u2028\u0085'])))
for field in ('depth','deepest'):
    for width in (2**32-1,2**32,2**64-1):
        emit(dict(op='walk',value=walk(**{field:width})))
        emit(receipt('h',w=walk(**{field:width})))
for name in names:
    emit(dict(op='evidence',value=dict(kind='checked',walk=dict(validator=name))))
for degraded in [[],['fallback']]:
    emit(dict(op='walk',value=walk('exact-state',exact_degraded=degraded),display=True))
emit(dict(op='walk',value=walk(roots=['\x01\b\f\r\t\n"\\'])))
emit(dict(op='claim',value=dict(fact='custom',detail='',verdict='unknown',obligation='x',assuming=['b']),display=True))
emit(dict(op='game',app='g',pin='d',legs=[dict(arch='a',digest=None,reason=None)]))
# G4 and G5. Competing replays must report the claim first, even when
# its two states differ only in the high word.
high=replay|dict(session=2**32+1)
emit(high|dict(op='replay'))
r=receipt('fuuuuuu',properties=[nested])
r['claims'][0]['counterexample']=high
emit(r)
# K5. A bad width anywhere in the request precedes domain errors.
for field in ('depth','deepest'):
    for width in (2**32-1,2**32):
        later=walk(**{field:width})
        emit(dict(op='claim',value=nested|dict(evidence=dict(kind='of',walk=later))))
        emit(receipt('h',facts=facts[1:],w=later))
        prop=dict(fact="custom",detail="",verdict='held',evidence=dict(kind='of',walk=later))
        emit(r|dict(properties=[prop]))
# Prechecking a successful replay must not render it twice.
emit(dict(op='claim',value=nested|dict(counterexample=replay)))
