"""Run the full test inventory in batches to bound peak linked disk space."""
import json,subprocess,shlex,re,os
from collections import Counter
from pathlib import Path

def inventory(tree):
    cmd=['cargo','metadata','--manifest-path',str(tree/'Cargo.toml'),'--no-deps','--offline','--locked','--format-version','1']
    metadata=json.loads(subprocess.check_output(cmd))
    pkg=next(p for p in metadata['packages'] if p['name']=='exact-static-web')
    tests=sorted(t['name'] for t in pkg['targets'] if 'test' in t['kind'] and t['test'])
    assert tests and {'grouped_list','height_drag','events','keyed-stack'}.issubset(tests)
    yield ['--lib']
    for i in range(0,len(tests),6):
        yield [word for test in tests[i:i+6] for word in ['--test',test]]
    yield ['--doc']

def failed_names(part):
    # A failing test can include a nested Cargo transcript in its stdout.
    # Only libtest's outer status lines belong to the enclosing target.
    return re.findall(r'^test (.+) \.\.\. FAILED$',part.split('\nfailures:\n',1)[0],re.M)

def execute(work,tree,env,runner,stage):
    host=subprocess.check_output(['rustc','-vV'],text=True).split('host: ')[1].splitlines()[0]
    env=env.copy()
    env['CARGO_TARGET_'+host.upper().replace('-','_')+'_RUNNER']='python3 -B '+str(Path('oracle/prune.py').resolve())
    stats=Counter()
    trace=Path(env['WINDOWS_TRACE'])
    trace.write_text('')
    records=[]
    errors=[]
    names=[]
    for i,options in enumerate(inventory(tree)):
        command=runner+['cargo','test','--manifest-path',str(tree/'Cargo.toml'),'--offline','--locked','--no-fail-fast','-p','exact-static-web']+options
        log=work/f'batch-{i}.log'
        with log.open('w') as fp:
            code=subprocess.run(command,env=env,stdout=fp,stderr=subprocess.STDOUT).returncode
        body=log.read_text(errors='replace')
        counts=Counter()
        sections=re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',body)
        for part in sections:
            results=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part,re.M)
            if not results:continue
            p,f,g=map(int,results[-1])
            counts.update(passed=p,failed=f,ignored=g,targets=1)
            if f or 'test result: FAILED.' in part:
                names.extend(failed_names(part))
                errors.append(part)
        if code and not counts['failed']:errors.append(body)
        print('batch',i,code,dict(counts),flush=True)
        complete=(counts['targets']==max(1,options.count('--test')) and code==(101 if counts['failed'] else 0))
        records.append(dict(complete=complete,command=shlex.join(command).replace(str(work),'$TMPDIR'),exit=code,**counts))
        stats.update(counts)
        stage['crate']=dict(stats,exit=max(r['exit'] for r in records),batches=records,summaries=stats['targets'],failed_tests=sorted(names),failures=names)
        (work/'batches.json').write_text(json.dumps(stage['crate'],indent=2)+'\n')
    stage['crate']['observed']=dict(Counter(row.split('\t')[-1] for row in trace.read_text().splitlines()))
    if errors:
        output='\n'.join(errors)
        output=output.replace(str(work),'$TMPDIR').replace(str(os.environ['CARGO_TARGET_DIR']),'$CARGO_TARGET_DIR')
        output=output.replace(str(Path.cwd().parent),'$WEB').replace(str(Path.home()),'$HOME')
        output=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',output)
        Path('oracle/failures/crate.txt').write_text('\n'.join(line.rstrip() for line in output.splitlines())+'\n')
    compare_stock(stage)

def panic_cases(report):
    """Pair outer libtest case names with panic locations, ignoring thread IDs."""
    sites={}
    for case,body in re.findall(r'(?ms)^---- ([^\n]+) stdout ----\n(.*?)(?=^---- [^\n]+ stdout ----|^failures:\n|\Z)',report):
        match=re.search(r"(?m)^thread '[^\n]+'(?: \(\d+\))? panicked at ([^\n]+)",body)
        if match:
            sites[case]=(match[1],body.strip())
    return sites

def compare_stock(stage):
    # A common location does not imply the same message or cause.
    for label,package in [('crate','exact-static-web'),('dependent','exact-web-routes-check')]:
        reference=Path('../oracle/failures/stock-'+package+'.txt')
        subject=Path('oracle/failures/'+label+'.txt')
        suite=stage.get(label,{})
        if not suite.get('failed') or not reference.exists() or not subject.exists():continue
        stock={c:v[0] for c,v in panic_cases(reference.read_text()).items()}
        linked={c:v[0] for c,v in panic_cases(subject.read_text()).items()}
        common=set(stock)&set(linked)
        suite['stock_panics']=dict(path=str(reference),matching_names=len(common),
            matching_locations=sum(stock[c]==linked[c] for c in common),
            different_locations={c:[stock[c],linked[c]] for c in sorted(common) if stock[c]!=linked[c]},
            additional=sorted(set(linked)-set(stock)))
    compare_controls(stage)

def compare_controls(stage):
    def normalized(name):
        text=Path('oracle/failures/'+name+'.txt').read_text().replace('$TMPDIR/linked','$RUST_TREE')
        text=re.sub(r"(?m)^(thread '[^\n]+') \(\d+\) panicked",r"\1 panicked",text)
        text=text.replace('note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n','')
        return panic_cases(text)
    for control,label in [('list-browser','crate'),('routes','dependent'),('pixels','painted'),('keyed-stack','keyed')]:
        if not stage.get(label,{}).get('failed'):continue
        if not Path('oracle/failures/stock-'+control+'.txt').exists():continue
        stock=normalized('stock-'+control)
        linked=normalized(label)
        stage[label]['local_control_matches']={c:stock[c]==linked.get(c) for c in sorted(stock)}
