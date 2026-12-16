"""Run a distinct changed copy of each export with its own unchanged test logic."""
import json, re

# Export suffix, test suffix, original source and replacement, one per line.
seeds = r"""
resolve resolution action==6 action==7
reason_json reason_variants node>7 node>=7
route_table route_fields rows.len%4!=0 rows.len%4==0
issue refusals catalog[0]=4 catalog[0]=6
routes tables dst[0]!=91 dst[0]==91
entries inputs tag!=6 tag==6
json_error syntax line+=1 line+=2
apply files values.len==0 values.len!=0
segments segments pos!=data.len pos==data.len
frontier frontier if~at<count if~at<=count
prepend insert_order existing.len>2 existing.len>3
status_map status_keys flags[i]!=1 flags[i]==1
navigate probe_schedule target==count target!=count
destinations shells if~fixed: if~not~fixed:
winners shells b:~sorted[i+1])==0 b:~sorted[i+1])!=0
field dispatch id==title id!=title
enabled boundaries nodes[i]==head nodes[i]!=head
patch_end boundaries not~fragment fragment
web_head_emit emit_0 if~split: if~not~split:
patch mount pos<0 pos>=0
limit entry_retry value>WEB_PAGES_MAX value>=WEB_PAGES_MAX
known entry_retry flags[i]==0 flags[i]!=0
populate dispatch count>limit count>=limit
entry entry_retry count>=limit count>limit
file entry_retry head/ heads/
cold cold_85 href[0]!=47 href[0]==47
path_head boundaries start:~0)<0 start:~0)>=0
statuses dispatch if~redirect if~not~redirect
admit commit state[0]+=1 state[0]+=2
overflow boundaries exceeds exceeded
query_free query_scope arms[row+1]!=0 arms[row+1]==0
closure closure marks[dst]=1 marks[dst]=2
name name_18 if~hash<0 if~hash>=0
candidate scripts or~base_find and~base_find
is_static boundaries tag==0 tag==1
record record_priority if~draws: if~not~draws:
split scripts fixed~or~tab fixed~or~not~tab
settle scripts if~tab: if~not~tab:
visible priority key~and~width key~or~width
timer priority due[i]<due due[i]<=due
handler priority if~navigate: if~not~navigate:
probe scripts if~sent: if~not~sent:
web_native_route_prove proof_cycle kind:~17 kind:~16
pending request_order gates[j]==0 gates[j]!=0
affected request_order persisted[id]!=0 persisted[id]==0
written timer_frontier seeds[i*2+1]==0 seeds[i*2+1]!=0
valid_root id_0 root.len==0 root.len==1
row rows 308 307
request route_wire canonical canonicaX
answer route_wire tag=1 tag=0
literal boundaries not~notfound notfound
removed remedy count-1 count+1
static boundaries return~build return~not~build
any eligibility flags[i]==1 flags[i]==0
scalar eligibility and~not~web_pages_any and~web_pages_any
arms eligibility not~navigate navigate
markup eligibility if~reply: if~not~reply:
host redirect exact-path exact_path
redirect redirect upper:~true upper:~false
web_static_pages_read file_21 index.html index.htm
enumerate order ids[n-1],~b:~sorted[i])!=0 ids[n-1],~b:~sorted[i])==0
push order stop-existing stop+existing
continuity dropped if~not~found: if~found:
external boundaries Route Routes
"""

def check(text, tests, work, laser, run):
    def bodies(s):
        return dict(re.findall(r'(?m)^pub fn (\w+)(\(.*\n(?:\t.*\n?)+)',s+'\n'))
    prod=bodies(text)
    original=bodies(tests)
    changes={}
    # Witnesses may share a private capacity or byte comparator.
    helpers=re.findall(r'(?m)^fn web_pages_\w+\(.*\n(?:\t.*\n?)+', tests+'\n')
    batch=[text,*helpers]
    bypass=[text,*helpers]
    for line in seeds.strip().splitlines():
        name,case,before,after=line.split()
        if not name.startswith('web_'): name='web_pages_'+name
        case='test_web_pages_'+case
        before,after=before.replace('~',' '),after.replace('~',' ')
        assert before in prod[name] and name+'(' in original[case],line
        assert name not in changes
        mutant='fault_'+name
        changes[name]=[case,before,after]
        stub='skip_'+name
        signature=prod[name].splitlines()[0]
        value='false' if signature.endswith('bool:') else '0'
        skip_case='test_web_pages_keep_activation' if name=='web_pages_split' else case
        bypass.extend(['fn '+stub+signature+'\n\treturn '+value+'\n',
                       'pub fn test_'+stub+original[skip_case].replace(name+'(',stub+'(')])
        batch.append('fn '+mutant+prod[name].replace(before,after,1))
        batch.append('pub fn test_'+mutant+original[case].replace(name+'(',mutant+'('))
    assert changes.keys()==prod.keys(),changes.keys()^prod.keys()
    program=work/'faults.lsrk'
    program.write_text('\n'.join(batch))
    results=json.loads(run(laser,'test',program,'--json',fail=True))
    assert results['failed']==len(changes) and not results['passed'],results
    program=work/'default_returns.lsrk'
    program.write_text('\n'.join(bypass))
    skipped=json.loads(run(laser,'test',program,'--json',fail=True))
    assert skipped['failed']==len(changes) and not skipped['passed'],skipped['failures'][:4]
    return dict(refused=results['failed'],default_returns_refused=skipped['failed'],
                arms=results['arms'],changes=changes)

def audit(text, tests, work, laser, run):
    """Replay every non-equivalent escape, including the two caught only by the generator."""
    funcs = dict(re.findall(r'(?m)^(?:pub )?fn (\w+)(\(.*\n(?:\t.*\n?)+)',text+'\n'+tests+'\n'))
    owner = 'if (flags&1)!=0: return web_pages_reason(kind: 16, payload: id)'
    persist = 'if (flags&2)!=0: return web_pages_reason(kind: 17, payload: id)'
    faults = [
        ('m03','path','query','q>=0','q>0'),
        ('m08','frontier','frontier','at>=count','at>count'),
        ('m09','web_native_route_prove','slots',owner+'\n\t\t'+persist,persist+'\n\t\t'+owner),
        ('m11','removed','removed','count>1','count>2'),
        ('m12','table','table','b<a','b<=a'),
        ('m14','push','table','ids[i]>=existing','ids[i]>existing'),
        ('m17','web_native_route_prove','slots','let mutation=slots[2*id]\n\t\tif mutation!=0: return web_pages_reason(kind: 2, payload: mutation)\n\t\t',''),
        ('m18','frontier','frontier','state[1]>=documents','state[1]>documents'),
        ('m20','segments','segments','(data.len-5)/5','(data.len-5)/4'),
    ]
    parts=[text]
    for label, name, case, old, new in faults:
        if not name.startswith('web_'): name='web_pages_'+name
        fn='audit_'+label
        body=funcs[name]
        assert body.count(old)==1,(label,old)
        test=funcs['test_web_pages_audit_'+case]
        assert name+'(' in test
        parts.extend(['fn '+fn+body.replace(old,new),
                      'pub fn test_'+fn+test.replace(name+'(',fn+'(')])
    path=work/'audit_faults.lsrk'
    path.write_text('\n'.join(parts))
    info=json.loads(run(laser,'test',path,'--json',fail=True))
    assert info['failed']==len(faults) and not info['passed'] and not info['entry_errors'],str(info)[:600]
    return [label for label,*_ in faults]
