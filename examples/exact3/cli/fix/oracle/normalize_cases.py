"""Valid JSON arrays that require typed diagnostics or exact refusals."""
from pathlib import Path
import json

base=dict(id="a",severity="error",message="msg",related=[],fixes=[],doc="",consequences=[],**{"class":"usage"})
def add(x):
    print(json.dumps([x],separators=(',',':')))

# Directed cases at the start also run against the independent K backends.
row=[base.get(k) for k in 'id class severity message range lost expected actual related host_fact fixes doc consequences'.split()]
fix=dict(title='fix',applicability='none',action=['edit',[]])
print('[]')
add(row)
print('[{"\\u0069d":false,'+json.dumps(base)[1:]+']')
print(json.dumps([base,base,False]))
add({**base,'fixes':[fix]})
add({**base,'class':{'usage':None}})
add({**base,'range':['a',0,42,2**64-1,7]})
add({**base,'host_fact':['h','f']})
add({**base,'class':'z'})
add({**base,'class':{'usage':False}})
add({**base,'related':[[['p',1,2,3,4],'note']]})
add({**base,'unexpected':1,'a':1})
add({**base,'fixes':[{**fix,'action':['edit',[['f','v',[[0,1,'',0]]]]]}]})
add({**base,'fixes':[{**fix,'action':['edit',[['f','v',[],0]]]}]})
add({**base,'fixes':[{**fix,'action':['command',['ls']]}]})
add({**base,'fixes':[{**fix,'action':['command',['ls'],0]}]})
add({**base,'fixes':[{**fix,'action':{}}]})
add({**base,'consequences':[row]})
add({**base,'range':['a',-3,0,0,0]})
add({**base,'actual':0})
for x in [1.2,1e38,'a\t🚀\n',None,{},[],row+[0],row[:4],False]:add(x)
bad=[None,False,0,-5,1.2,"x",{},[],[1],["x"],["x"]*20]
more=[dict(**base,other=True)]
for key in ['class','related','id','host_fact','range','severity','fixes']:
 for v in [None,{},[{}],False,1,[],[0],'q',{'usage':{}},{'usage':None}]:
  more.append({**base,key:v})
for action in [None,False,{},[],['edit',[]],{'kind':'edit'}, {'kind':2}, {'kind':'command','files':[]}, {'kind':'other'}, {'kind':'edit','files':[[]]}]:
 more.append({**base,'fixes':[dict(title='A',applicability='none',action=action)]})
a=bad+more
for v in a:add(v)
bad=bad+["\u0000🚀\t",1e38,2**64-1,1.0,{"a":0,"b":2}]
r=dict(file='p',column=1,start=1,end=1,line=1)
repl=dict(start=1,end=2,text='x')
file=dict(file='path',revision='1',replacements=[repl])
action=dict(kind='edit',files=[file])
fix=dict(title='fix',applicability='none',action=action)
def variants(v,keys):
 for k in keys:
  for b in bad:
   yield {**v,k:b}
  yield {x:y for x,y in v.items() if x!=k}
 arr=[v.get(k) for k in keys]
 for i in range(len(arr)+1):yield arr[:i]
 yield arr+[0]
 for i in range(len(arr)):
  for b in bad: yield arr[:i]+[b]+arr[i+1:]
for v in variants(base,'id class severity message range lost expected actual related host_fact fixes doc consequences'.split()):add(v)
for v in variants(r,'file start end line column'.split()):add({**base,'range':v})
def structure(x):add({**base,'fixes':[x]})
def act(x):structure({**fix,'action':x})
for v in variants(fix,list(fix)):structure(v)
for v in variants(action,list(action)):act(v)
for v in variants(file,list(file)):act({'kind':'edit','files':[v]})
for v in variants(repl,list(repl)):act({'kind':'edit','files':[{**file,'replacements':[v]}]})
for v in variants({'kind':'command','argv':['cmd']},['kind','argv']):act(v)
for line in Path(__file__).with_name('decoded.jsonl').read_text().splitlines():
 c,raw,_=json.loads(line)
 if c==20:print(raw)
for v in [1,2,'a',None,{},False]:
 print('[{"id":'+json.dumps(v)+','+json.dumps(base)[1:]+']')
for s in [['edit'],['command'],['edit',[],1,2,3],['command',["x"],None],['edit',None],['edit',[],1]]:
 act(s)
for v in [1e38,1.0,1e-9,2**63,2**64,-5,chr(0),'\u00ad']:
 act({'kind':'edit','files':[{'file':v,'revision':'','replacements':[]}]})
for v in [0.0, -0.0, 1.0, 1e-20,1e300,1e-300, 2**63,2**64, 'a\\b',chr(0), '\u0080', '\u0345', 'ä', '🌍']:
 add(v)
for b in [0, None,{},'z',[]]:
 add({**base,'class':{'usage':b}})
 add({**base,'class':{'usage':b,'finding':b}})
 add({**base,'fixes':[{**fix,'applicability':{'none':b}}]})
