"""Collect libtest output without treating stock failures as passes."""
from pathlib import Path
import re,os,subprocess,collections,json
from integration import filters,files
import check as c

def cases(log):
    text=log.read_text()
    header=text.split('\nfailures:\n',1)[0]
    rows=collections.defaultdict(list)
    for name,status in re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',header,re.M):
        rows[status].append(name)
    match=re.findall(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored',text,re.M)
    assert match and [len(rows[k]) for k in ['ok','FAILED','ignored']]==list(map(int,match[-1])),log
    return dict(rows)

def diagnostics(log):
    text=log.read_text()
    if '\nfailures:\n' not in text: return ''
    text=text.split('\nfailures:\n',1)[1]
    for key in ['CARGO_TARGET_DIR','RUST_TREE','LANE_ROOT','TMPDIR','HOME']:
        if os.getenv(key): text=text.replace(os.environ[key],'$'+key)
    text=re.sub('/(?:private/)?var/folders/[^ ]+?/T/','$TMPDIR/',text)
    text="\n".join(line.rstrip() for line in text.splitlines())
    return text.strip()+'\n'

def hits(log):
    groups=collections.defaultdict(set)
    for row in log.read_text().splitlines():
        name,op=row.split('\t')
        groups[name].add(op)
    return {k:sorted(v) for k,v in groups.items()}

def controls(work,exe):
    targets={'worker':'missing_processor_queries_are_refused','browser':'a_record_from_before_the_browser_pool_reads',
             'closure':'closure_visits_only_requests','limits':'hourly_limits_use_wall_readings',
             'commands':'hourly_partition_keeps_the_order_of_commands_and_grouped_rows'}
    for op,test in targets.items():
        cmd=[str(exe),test,'--test-threads=1']
        dest=work/'integrated/loop'
        assert '1 passed; 0 failed' in c.run(cmd,cwd=dest)
        result=c.run(cmd,cwd=dest,env=dict(os.environ,LO_DISPATCH_BYPASS=op),fail=True)
        assert 'disabled dispatch operation' in result and '1 failed' in result,op
    (work/'controls.json').write_text(json.dumps(targets,indent=2))
    return targets

def collect(work,stock=None,retries=()):
    stock=stock or work/'stock.log'
    adapter=work/'adapter.log'
    a=cases(adapter)
    s=cases(stock)
    def names(d): return set().union(*d.values())
    extra=names(a)-names(s)
    assert not names(s)-names(a) and all(x.endswith('missing_processor_queries_are_refused') for x in extra)
    changed=sorted(set(a['FAILED'])^set(s['FAILED']))
    data=dict(command=' '.join(c.cargo+filters),stock=s,adapter=a,additional_adapter_only=sorted(extra),
              different_failures=changed,matched=not changed,calls=hits(work/'calls.tsv'),
              negative_controls=json.loads((work/'controls.json').read_text()))
    logs=dict(stock=stock,adapter=adapter)
    for kind,filename,label in [('extended','owner.tsv','outer_owner'),('combined','combined.tsv','full_graph')]:
        logs[kind]=work/(kind+'.log')
        result=cases(logs[kind])
        calls=hits(work/filename)
        data[label]=dict(cases=result,calls=calls)
        assert len(set().union(*result.values()))==5
        assert all(name in calls for name in result['ok']),kind
    logs['live']=work/'live.log'
    data['live_targets']=dict(cases=cases(logs['live']),calls=hits(work/'live.tsv'))
    data['retries']={}
    for name in retries:
        logs[name]=work/(name+'.log')
        data['retries'][name]=cases(logs[name])
    reports={name:diagnostics(log) for name,log in logs.items()}
    Path('oracle/failures.log').write_text(''.join('--- '+name+' ---\n'+msg for name,msg in reports.items() if msg))
    Path('oracle/integration.json').write_text(json.dumps(data,indent=2)+'\n')
    return data

if __name__=='__main__':
    import sys
    if sys.argv[1:] == ['controls']:
        print(controls(c.work,c.work/'adapter-test'))
    else:
        print(collect(c.work,Path(sys.argv[1]) if len(sys.argv)>1 else None,sys.argv[2:])['different_failures'])
