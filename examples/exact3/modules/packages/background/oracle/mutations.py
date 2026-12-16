"""Seed one independent edit per witness. Clone just the call path to
each edit so laser test can compile a batch without sharing faulty bodies."""
import re

# Function, before, after, index of a Rust witness in vectors.jsonl
seeds=[
('validate','ms>=BG_MIN','ms>BG_MIN',115),
('validate','ms<=9223372036854775807','ms<9223372036854775807',117),
('validate','and ms<=9223372036854775807','or ms<=9223372036854775807',108),
('validate','bg_blank(task)','task.len==0',111),
('validate','x: ms','x: 0',118),
('schema','BGTaskSchedulerPermittedIdentifiers','NoIdentifiers',107),
('target','\t\tp=bg_put(edit dst:, p:, s: target)','\t\tp=bg_put(edit dst:, p:, s: b"web")',107),
('schema','processing','uploading',107),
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
('settled_reply','SessionDestroyed { session_id','Destroyed { session_id',134),
('settled_reply','Custom { code','Other { code',135),
('first','id<=low','id>=low',180),
('delivered','second: c, edit dst','second: outcome, edit dst',181),
('schedule','UnknownOperation','Unsupported',182),
('after','e<s.len and s[e]==44','e<s.len or s[e]==44',186),
('unit','c==102','c==103',185),
('granted','if h>g.len-i: return false','if h>g.len-i: return true',183),
('ids','if e>=s.len: return BG_FULL-1','if e>=s.len: return BG_FULL',184),
('native','base_validate(s)!=as_u64(s.len) or ','',184),
('door',' or base_validate(c)!=as_u64(c.len)','',184),
('settled_reply','if custom==s.len: return BG_FULL-1','if custom==s.len: return BG_FULL',184),
('step','if base_validate(s)!=as_u64(s.len): return BG_FULL-1','if base_validate(s)!=as_u64(s.len): return BG_FULL',184),
('step','if end<begin: return BG_FULL-1','if false: return BG_FULL-1',187),
('concat','if other<right.len','if other<=right.len',188),
('android_only','if not gr_eq','if gr_eq',107),
('target','not tv and not web','not tv or not web',107),
('target','s: BG_WEB','s: b"Web"',107),
('panic','c==34','c==35',141),
('panic','c==91','c==92',138),
('panic',' or c==102','',137),
('panic','b"number"','b"string"',139),
('step','if enqueue and bg_bad_index','if false and bg_bad_index',141),
('step','if reg and bg_bad_index','if false and bg_bad_index',138),
('step','if enqueue or done<s.len:\n\t\tif bg_bad_index','if enqueue:\n\t\tif bg_bad_index',142),
('step','if bg_bad_index(s:, at: receipts)','if false',145),
('step','key: b"completedTransfers", c: s[durable]','key: b"syncTasks", c: s[durable]',144),
('step','key: b"syncTasks", c: s[durable]','key: b"sync", c: s[durable]',139),
('bad_index','and not bg_is','and bg_is',146),
('update','value: b"null"','value: b"{}"',147),
('update','if at<s.len: return bg_copy','if false: return bg_copy',148),
('put','p>dst.len','p>=dst.len',189),
('put','s.len>dst.len-p','s.len>=dst.len-p',189),
('put','s.len>dst.len-p','s.len>dst.len+p',189),
('nth','at>=s.len or s[at]!=91','false',190),
('copy','at>=s.len','at>s.len',190),
('change','e>=s.len or e-i<2','e>=s.len and e-i<2',190),
('granted','gr_lower(host[j])!=g[i+j]','false',105),
('redirect','if code!=0:','if code==1:',105),
('redirect','if code!=0:','if code==2:',106),
('step','if enqueue or done<s.len:\n\t\tif bg_bad_index','if enqueue or done<=s.len:\n\t\tif bg_bad_index',153),
('step','if enqueue or done<s.len:\n\t\tif bg_bad_index','if true:\n\t\tif bg_bad_index',154),
('step','if p==BG_FULL-1: return p\n\tp=bg_put(edit dst:, p:, s: b",','if false: return p\n\tp=bg_put(edit dst:, p:, s: b",',191),
('step','if p==BG_FULL-1: return p\n\tp=bg_put(edit dst:, p:, s: b"}','if false: return p\n\tp=bg_put(edit dst:, p:, s: b"}',191),
('schedule','count>tmp.len','count>=tmp.len',192),
('schedule','count>tmp.len','false',192),
('wake','r>tmp.len','r>=tmp.len',192),
('native','bg_is(s: a, at: tag, text: b"\\"resumed\\"")','true',192),
('concat','at<left.len','at<=left.len',193),
('granted','for j in 0..<h:', 'for j in 1..<h:',167),
('granted','for j in 0..<h:', 'for j in 0..<(h-1):',168),
('hop','base_validate(url)!=as_u64(url.len)','false',194),
('call','false,true,false','true,true,false',0),
('call','false,true,false','false,false,false',0),
('call','false,true,false','false,true,true',0),
('call','s: BG_PACKAGE','s: b"other"',0),
('debug','x==0:', 'x==127:',155),
('debug','upper: false','upper: true',157),
('debug','&1)!=0','&1)==0',161),
('concat','if comma:', 'if false:',195),
('held','last>foreign+1', 'false',195),
('debug','next>=end','next>end',196),
('first','var low: u64=0xffffffffffffffff','var low: u64=0xfffffffffffffffe',197),
('first','id<=low','id<low',197),
('row','not door and bg_true','bg_true',198),
('unit','base_hex4_strict(','base_hex4(',199),
('panic','b" in JSON "', 'b" in Json "',200),
('panic','n>tmp.len','n>=tmp.len',200),
('fields','return 64+slot','return 63+slot',201),
('fields','(seen|bit)','(seen&bit)',201),
('fields','return 16+slot','return 17+slot',202),
('fields','return 32+slot','return 33+slot',202),
('fields','ordinal==as_u64(slot)','as_u32(ordinal)==slot',202),
('fields','return 9','return 8',202),
('codec','shape==1','shape==2',201),
('history','i: 5','i: 4',203),
('history','rows+=1','rows+=2',203),
('history','not lend','lend',203),
('codec','action==9','action==8',204),
('codec','return action&255','return action',204),
('codec','shape==6','shape==7',204),
('codec','shape==8','shape==7',204),
('update','n>tmp.len','false',205),
('update','n>tmp.len','n>=tmp.len',205),
# Round 3. Test each finite cost with both variants of A.
('outcome','limit<0xffffffffffffffff','limit<0xfffffffffffffffe',170),
('outcome','limit<0xffffffffffffffff','limit<0xfffffffffffffffe',171),
('outcome','count=limit/cost','count=limit/cost\n\tif limit==0xfffffffffffffffe: count=pending',170),
('outcome','count=limit/cost','count=limit/cost\n\tif limit==0xfffffffffffffffe: count=pending',171),
('outcome','limit<0xffffffffffffffff','true',172),
('outcome','limit<0xffffffffffffffff','true',173),
('debug','end-at<2','end-at<3',174),
('debug','end-at<2','end-at<3',175),
('debug','&1)!=0','&1)==0',176),
('debug','end-at<2','end-at<4',177),
('segment','url.len>=8','url.len>8',206),
('segment','value=443','value=80',206),
('segment','value=80','value=81',206),
('segment','value>65535','value>=65535',206),
('segment','value>65535','value>65536',207),
('segment','c<=32','c<32',207),
('segment',' or c==127','',207),
('segment','if phase==3: return 1','if phase==4: return 1',208),
('segment','phase=5','phase=2',208),
('segment','n==host.len','n<=host.len',209),
('segment','port==value','port!=value',209),
('segment','same and gr_eq','same or gr_eq',209),
('segment','if same: value','if not same: value',209),
('segment','url.len<7 or not gr_ci(a: url.take(7), b: b"http://")','false',210),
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
    for i in range(0,len(seeds),64):
        end=min(i+64,len(seeds))
        name=f'seed{i}'
        (tmp/(name+'.lsrk')).write_text(mutation_group(src,tests,i,end))
        from test_report import verify_tests
        names=verify_tests(run,laser,name,name+'.lsrk',(tmp/(name+'.lsrk')).read_text(),False)
        assert set(names)=={f'test_mutation_{n}' for n in range(i,end)}
        refused.extend(names)
    return len(refused)
