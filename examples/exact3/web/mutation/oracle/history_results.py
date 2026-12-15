"""Keep fixture disagreements visible alongside the direct K vs Rust checks."""
from pathlib import Path
import json,re,subprocess,os
from suites import offline,totals
from resume import digest

def reports(tree,log):
    result={}
    for name in ['aliases','ranges']:
        p=tree/'target'/('webrt-history-'+name+'.json')
        data=p.read_bytes()
        result[name]=dict(count=len(json.loads(data)),sha256=digest(data))
    result['unique'],result['candidates']=map(int,re.search(r'saves histories: (\d+) unique / (\d+) schedules',log).groups())
    assert result['unique']+result['aliases']['count']==result['candidates']
    return result

def report_case(work,side,path):
    output=path.read_text()
    lines=[s[:210] for s in output.splitlines() if s.startswith(('saves histories:', 'mutation_histories ', 'thread ', 'assertion ', '  left:', ' right:', 'test result:', 'error:'))]
    (work/(side+'-history-summary.txt')).write_text('\n'.join(lines)+'\n')

def pinned():
    rust=Path(os.environ['RUST_TREE'])
    names=['web/tests/'+n+'.rs' for n in ['saves','support/saves','support/saves_product']]
    names.append('apps/web-fixture/saves/histories.json')
    return dict(rust=os.environ['EXACT3_PIN'],files={n:digest((rust/n).read_bytes()) for n in names})

def stock(work,resume):
    tree=work/'stock'
    log=work/'stock-distinct.log'
    args=['cargo','test','--offline','--locked','-p','exact-static-web','--test','saves',
          '--','--ignored','--exact','saves_hourly_distinct_histories','--nocapture']
    info=pinned()
    for name,value in info['files'].items():assert digest((tree/name).read_bytes())==value
    stamp=work/'stock-distinct.json'
    meta=json.loads(stamp.read_text()) if resume and stamp.is_file() else {}
    reused=(meta.get('inputs')==info and log.is_file() and meta['output']==digest(log.read_bytes())
            and meta['reports']==reports(tree,log.read_text()))
    if not reused:
        print(' '.join(args),flush=True)
        with log.open('w') as out:
            rc=subprocess.run(offline(args),cwd=tree,stdout=out,stderr=subprocess.STDOUT).returncode
        meta=record(work,rc)
    report_case(work,'stock',log)
    return dict(meta,command=' '.join(args),reused=reused)

def record(work,rc):
    log=work/'stock-distinct.log'
    text=log.read_text()
    counts=totals(text)
    assert counts['passed']+counts['failed']==1
    meta=dict(inputs=pinned(),output=digest(log.read_bytes()),reports=reports(work/'stock',text),exit=rc,tests=counts)
    (work/'stock-distinct.json').write_text(json.dumps(meta,indent=2))
    return meta
