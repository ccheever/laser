import json
from replay import lit


def replay(oracle):
    tests=r'''
fn xf_output_test(op: u32,a,b,c,data,msg: Slice[u8]) -> bool:
    var d: FixedArray[u8,512]=fixed_new()
    var text: FixedArray[u8,512]=fixed_new()
    var sizes: FixedArray[u32,1]=fixed_new()
    let n=xcli_feedback_result(op:,a:,b:,c:,edit d: d.as_mut_slice(),edit text: text.as_mut_slice(),edit sizes: sizes.as_mut_slice())
    if n!=as_i64(data.len) or sizes[0]!=msg.len: return false
    return d.as_slice().eq_at(0,data) and text.as_slice().eq_at(0,msg)
'''.replace('    ','\t')
    seen=set()
    def add(op,data,text,a='',b='',c=''):
        nonlocal tests
        raw=json.dumps(data,ensure_ascii=False,separators=(',',':'),sort_keys=True) if data else ''
        case=op,a,b,c,raw,text
        if case in seen:return
        i=sum(v[0]==op for v in seen)
        seen.add(case)
        tests+=f'pub fn test_xcli_result_{op}_{i}() -> bool:\n\treturn xf_output_test(op: {op},a: {lit(a)},b: {lit(b)},c: {lit(c)},data: {lit(raw)},msg: {lit(text)})\n'
    for r,trace in map(json.loads,(oracle/'notes.jsonl').read_text().splitlines()):
        if 'data' not in r:continue
        obj=r['data']
        data=obj['data']
        label=obj['action']
        if r['text']=='disabled':add(49,obj,r['text'],label)
        elif label=='ack':add(6,obj,r['text'],data['receiptId'])
        else:add(dict(note=3,need=4,checkpoint=5)[label],obj,r['text'],trace[-1][1]['kind'],data['id'],trace[-1][0])
    for act,m,(obj,text,errors,events) in map(json.loads,(oracle/'local.jsonl').read_text().splitlines()):
        if act==20 and m==2:
            msg=errors[0]['message']
            add(47,None,msg,msg.split(': ',1)[1])
        if not obj:continue
        data=obj['data']
        if act in (2,7,9) and m==1:add({2:44,7:45,9:46}[act],obj,text)
        elif act==2:add(41,obj,text,data['sessionId'])
        elif act==9:add(42,obj,text,data['sessionId'],data['path'],data['sha256'])
        elif act==20:add(43,obj,text,'synthetic')
    for remove,m,(obj,text,errors,events),trace in map(json.loads,(oracle/'submit.jsonl').read_text().splitlines()):
        op=trace[-1][3]
        if obj:
            data=obj['data']
            add(op,obj,text,data.get('path',data.get('id','')),data.get('reason',''))
        elif op not in (25,36,37) or (not remove and m==31):
            msg=errors[0]['message']
            status=next((str(t[2]) for t in trace if t[0]==10),'')
            args={26:(),27:('d',),28:('bad id',),29:(status,'write failed'),30:(status,'{"id":"d","deleteToken":"stub"}'),31:(),32:(),33:('d','save failed'),34:('d','save failed'),35:(status,'{"id":"d","deleteToken":"stub"}'),39:('bad id',),40:('invalid id','s'),48:('s',msg.partition(': ')[2])}
            if m==31: op=48
            add(op,None,msg,*args[op])
    return tests

def mutations(run,batch,body,tests):
    seeds=[('id','if tag==1:', 'if tag==4:', 'result_20_0'),
        ('escape','if tag==2:', 'if tag==4:', 'result_42_0'),
        ('checkpoint','op==5:', 'op==50:', 'result_5_0'),
        ('ack','Acknowledged receipt', 'Acknowledged item', 'result_6_0'),
        ('cancelled','cancelled','canceled','result_22_0'),
        ('retry','queue outbox after HTTP','queue outbox HTTP','result_29_0'),
        ('disabled','op==45:','op==55:', 'result_45_0'),
        ('error','delete rejected','delete refused','result_35_0'),
        ('write','Staged session','Saved session','result_42_0'),
        ('clear','Cleared local','Cleared all','result_43_0')]
    return batch.refuse(run,body,tests,['results'],seeds,3,'feedback')
