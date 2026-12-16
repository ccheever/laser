"""Replay the input expressions from the original module test, preserving call order."""
from pathlib import Path
import re

def generate(package):
    src=(package/'tests/local_modules.rs').read_text()
    start=src.index('fn live_samples_commit')
    prefix=src[:start]
    tail=src[start:].replace('fn live_samples_commit','fn harvest_live_samples_commit')
    def record(m):
        seq,arg=m.groups()
        return f'''{{let verdict=engine.publish_module_value(cap, {seq}, {arg});
        println!("SAMPLE {{}} {seq} {{:?}} {{}}",cap.ticket(),verdict,engine.accepts_reply(cap));verdict}}'''
    tail,count=re.subn(r'engine.publish_module_value\(cap, (\d+), (Value::\w+\(.*?\))\)',record,tail)
    assert count>0
    (package/'tests/ce_data.rs').write_text(prefix+tail+Path('oracle/host.rs').read_text())
    return count

def tests(report):
    rows=Path('oracle/live.tsv').read_text().splitlines()
    out=['pub fn test_ce_data_host_facts() -> bool:', '\tvar a: FixedArray[u64,10]=fixed_new()']
    changes=0
    count=0
    for row in rows:
        kind,op,*args=row.split()
        if kind=='SAMPLE':
            seq,v,active=args
            count+=1
            changed=v=='Accepted'
            changes+=int(changed)
            code={'Accepted':0,'Cancelled':14,'CommitRefused':15,'Dropped':4}[v]
            mode=1 if active=='false' else 0
            ok='false' if count==1 else 'true'
            out.append(f'\tif not ce_data_replay_sample(edit rows: a.as_mut_slice(), i: 0, t: {op}, s: {seq}, ok: {ok}, mode: {mode}, verdict: {code}, ticket: {op if changes else 0}, seq: {changes}, changed: {changes}): return false')
        elif op=='place':
            out.append(f'\tif ce_set_place({args[0]})!={args[1]}: return false')
        else:
            assert op=='time'
            out.append(f'\tif ce_set_time(epoch: {args[0]}, offset: {args[1]})!={args[2]}: return false')
    report['live']={'samples':count,'time_and_place':len(rows)-count}
    return '\n'.join(out+['\treturn true',''])
