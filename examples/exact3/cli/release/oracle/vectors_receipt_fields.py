import json
from vectors_build_record import cases, events


def replay(oracle):
    tests=[]
    good=[4,8,12,16,0]
    def call(slots,steps=0,inputs=0,parts=0,pub=False,replaced=False,live=False):
        a,b,c,d,e=slots
        return (f'xcli_receipt_field(loan: XcliReceiptLookup(directory: {a},app: {b},revision: {c},build: {d},error: {e}),'
                f'steps: {steps},inputs: {inputs},parts: {parts},publication: {int(pub)==1},replaced: {replaced},live: {live},'
                'edit cursor: cursor.as_mut_slice())').replace('True','true').replace('False','false')
    for i,doc in enumerate(cases(oracle)):
        r=json.loads(doc)
        steps=r['steps']
        p=r.get('publication',{})
        tests.append(f'''pub fn test_xcli_fields_{i}() -> bool:
	var cursor: FixedArray[u32,5]=fixed_new()''')
        step=-1
        part=0
        for op,_,flags,_ in events(r):
            size=len(steps[step]['inputs']) if 0<=step<len(steps) else 0
            expr=call(good,len(steps),size,len(p.get('selection',{})),bool(p),
                      'plan_replaced_in_place' in p,'live_plan_revision' in p)
            tests.append(f'	if {expr}!={op}: return false')
            if op==1:
                step+=1
                n=0
                tests.append(f'	if cursor[1]!={step} or cursor[2]!=0: return false')
            if op==2:
                n+=1
                tests.append(f'	if cursor[1]!={step} or cursor[2]!={n}: return false')
            if op==5:
                part+=1
                tests.append(f'	if cursor[3]!={part}: return false')
        tests.append(f'	return cursor[4]=={flags} and cursor[0]==9 and {expr}==99\n')
    tests.append('''pub fn test_xcli_fields_slots() -> bool:
	var cursor: FixedArray[u32,5]=fixed_new()''')
    for i in (0,2,3,4):
        slots=good.copy()
        slots[i]=1 if i==4 else 0
        tests.append(f'	if {call(slots)}!=99: return false')
    tests.append(f'''	cursor[0]=3
	cursor[1]=4294967295
	if {call(good,4294967295)}!=99: return false
	cursor[1]=4294967294
	if {call(good,4294967295)}!=8: return false
	return cursor[1]==4294967295
''')
    return '\n'.join(tests)
