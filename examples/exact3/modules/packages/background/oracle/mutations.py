"""Seed one independent edit per witness. Clone just the call path to
each edit so laser test can compile a batch without sharing faulty bodies."""
import re

# Function, before, after, index of a Rust witness in vectors.jsonl
seeds=[
('validate','ms>=BG_MIN','ms>BG_MIN',113),
('validate','ms<=9223372036854775807','ms<9223372036854775807',115),
('validate','and ms<=9223372036854775807','or ms<=9223372036854775807',106),
('validate','bg_blank(task)','task.len==0',109),
('validate','x: ms','x: 0',116),
('schema','BGTaskSchedulerPermittedIdentifiers','NoIdentifiers',105),
('target','\t\tp=bg_put(edit dst:, p:, s: target)','\t\tp=bg_put(edit dst:, p:, s: b"web")',105),
('schema','processing','uploading',105),
('redirect','hop+=1','hop+=2',73),
('redirect','if code!=0','if code==1',73),
('granted','fetch and exact','exact',73),
('granted','port==g.read','port!=g.read',80),
('granted','gr_lower(host[j])','host[j]',79),
('hop','gr_ci(a: scheme, b: b"https")','gr_eq(a: scheme, b: b"https")',79),
('hop','not tls and','tls and',75),
('hop','c==47 or ','',98),
('hop',' or c==63','',78),
('hop',' or c==35','',79),
('hop','c<=32','c<32',94),
('hop',' or c==127','',97),
('hop',' or c==92','',95),
('hop',' or c==64','',93),
('hop','end==0','end==1',92),
('hop',' or close==1','',83),
('hop','close==a.len','close==0',84),
('hop','a[h]!=58 or ','',85),
('hop','h==0','h==1',90),
('hop',' or a.len-h==1','',89),
('hop','port>65535','port>=65535',82),
('hop','port>65535','port>65536',88),
('hop','not gr_digit(a[k])','false',77),
('hop','port=443','port=80',74),
('hop','port: u32=80','port: u32=81',78),
('initial','inFlightTransfers','inFlight',22),
('task','key: b"charging"','key: b"charged"',39),
('task','key: b"unmetered"','key: b"unused"',23),
('task','fallback: BG_MIN','fallback: 0',43),
('task','neg: true','neg: false',41),
('step','yes: reg or','yes: reg and',35),
('step','key: id)<s.len','key: id)<=s.len',37),
('step','skip=9','skip=8',27),
('step','TRANSFER_FAILED','FAILED',31),
('step','key: full, value: v','key: id, value: v',27),
('step','if enqueue: count=n','if enqueue: count=0',25),
('step','b",[]]"','b",[1]]"',61),
('intent','transfer:','task:',25),
('intent','idempotent','unknown',25),
('intent','key: b"url"','key: b"URL"',25),
('receipt','fallback: 0','fallback: 1',53),
('receipt','neg: false','neg: true',55),
('ids','fallback: 0','fallback: 1',69),
('change','if cmp!=0','if cmp==0',45),
('default','25000','25001',14),
('new','false,{},[]','true,{},[]',15),
('scoped','exact.','exact-',15),
('schedule','if bg_dead(s)','if false',21),
('schedule','if bg_empty(id)','if false',21),
('schedule','if bg_empty(a.tail','if false and bg_empty(a.tail',21),
('list','if cancel and bg_dead(s)','if false and bg_dead(s)',21),
('list','removed+=1','removed+=2',15),
('wake','if bg_dead(s)','if false',15),
('wake','UnknownTask','WrongTask',15),
('wake','index: 5','index: 7',15),
('outcome','pending<=expiry','pending<expiry',15),
('outcome','expiry<=count','expiry<count',15),
('outcome','limit<0xffffffffffffffff','limit<=0xffffffffffffffff',18),
('outcome','count=limit/cost','count=limit/cost+1',20),
('outcome','count=items','count=items+1',15),
('outcome','os-expiration','timeout',17),
('destroy','true,{},[]','false,{},[]',15),
('call','if bg_dead(s)','if false',0),
('admitted','if ok==c.len','if ok!=c.len',0),
('admitted','key: id, value: call','key: id, value: b""',1),
('run','door: true','door: false',0),
('delivered','index: 7, first: id, second: outcome','index: 5, first: id, second: outcome',11),
('delivered','right: c, other: more','right: c, other: c.len',11),
('drain','if owned==s.len','if owned!=s.len',1),
('held','b"true"','b"false"',8),
('cancel','key: id)==s.len','key: id)!=s.len',3),
('cancelled','text: b"null"','text: b"none"',5),
('settled','Settled','Settlement',0),
('settled_reply','SessionDestroyed { session_id','Destroyed { session_id',132),
('settled_reply','Custom { code','Other { code',133),
('first','id<=low','id>=low',153),
('delivered','second: c, edit dst','second: outcome, edit dst',154),
('schedule','UnknownOperation','Unsupported',155),
('after','e<s.len and s[e]==44','e<s.len or s[e]==44',159),
('unit','c==102','c==103',158),
('granted','if h>g.len-i: return false','if h>g.len-i: return true',156),
('ids','if e>=s.len: return BG_FULL-1','if e>=s.len: return BG_FULL',157),
('native','base_validate(s)!=as_u64(s.len) or ','',157),
('door',' or base_validate(c)!=as_u64(c.len)','',157),
('settled_reply','if custom==s.len: return BG_FULL-1','if custom==s.len: return BG_FULL',157),
('step','if base_validate(s)!=as_u64(s.len): return BG_FULL-1','if base_validate(s)!=as_u64(s.len): return BG_FULL',157),
('step','if end<begin: return BG_FULL-1','if false: return BG_FULL-1',160),
('concat','if other<right.len','if other<=right.len',161),
('android_only','if not gr_eq','if gr_eq',105),
('target','not tv and not web','not tv or not web',105),
('target','s: BG_WEB','s: b"Web"',105),
('panic','c==34','c==35',139),
('panic','c==91','c==92',136),
('panic',' or c==102','',135),
('panic','b"number"','b"string"',137),
('step','if enqueue and bg_bad_index','if false and bg_bad_index',139),
('step','if reg and bg_bad_index','if false and bg_bad_index',136),
('step','if enqueue or done<s.len:\n\t\tif bg_bad_index','if enqueue:\n\t\tif bg_bad_index',140),
('step','if bg_bad_index(s:, at: receipts)','if false',143),
('step','key: b"completedTransfers", c: s[durable]','key: b"syncTasks", c: s[durable]',142),
('step','key: b"syncTasks", c: s[durable]','key: b"sync", c: s[durable]',137),
('bad_index','and not bg_is','and bg_is',144),
('update','value: b"null"','value: b"{}"',145),
('update','if at<s.len: return bg_copy','if false: return bg_copy',146),
]

def mutation_group(src,tests,start,end):
    fns=dict(re.findall(r'(?m)^(?:pub )?fn (bg_\w+)(\([^\n]*\n(?:\t[^\n]*\n)*)',src))
    cases=[]
    for n in range(start,end):
        name,old,new,index=seeds[n]
        target='bg_'+name
        witness=tests[index]
        assert fns[target].count(old)==1, (name,old)
        needed=set()
        def visit(body):
            for fn in re.findall(r'\b(bg_\w+)\(',body):
                if fn not in needed:
                    needed.add(fn)
                    visit(fns[fn])
        visit(witness)
        assert target in needed
        changed={target}
        while True:
            before=len(changed)
            changed.update(fn for fn in needed if changed.intersection(re.findall(r'\b(bg_\w+)\(',fns[fn])))
            if len(changed)==before: break
        def rename(body):
            return re.sub(r'\bbg_\w+(?=\()',lambda m:f'bg_m{n}_'+m[0] if m[0] in changed else m[0],body)
        for fn,body in fns.items():
            if fn not in changed: continue
            if fn==target: body=body.replace(old,new)
            cases.append(rename('fn '+fn+body))
        cases.append(rename(re.sub(r'test_bg_\w+',f'test_mutation_{n}',witness)))
    return src+'\n'+'\n'.join(cases)

def check_mutations(src,tests,tmp,laser,run):
    refused=[]
    for i in range(0,len(seeds),16):
        end=min(i+16,len(seeds))
        name=f'seed{i}'
        (tmp/(name+'.lsrk')).write_text(mutation_group(src,tests,i,end))
        result=run(name,[laser,'test',name+'.lsrk'],False)
        hits=set(map(int,re.findall(r'FAIL test_mutation_(\d+):',result)))
        if hits!=set(range(i,end)):
            raise RuntimeError(f'survived: {set(range(i,end))-hits}\n{result[-500:]}')
        refused.extend(sorted(hits))
    return len(refused)
