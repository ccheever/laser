"""Count libtest targets once even if a fixture spawns its own test binary."""
from pathlib import Path
from collections import Counter,defaultdict
import re, os, csv, hashlib

def sections(log):
    return re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',log)[1:]

def summary(log):
    counts=Counter()
    for group in sections(log):
        matches=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',group)
        if matches:
            passed,failed,ignored=map(int,matches[-1])
            counts.update(passed=passed,failed=failed,ignored=ignored,targets=1)
    return dict(counts)

def failures(log):
    cases=defaultdict(list)
    for group in sections(log):
        target=re.match(r'\s*Running tests/(.+?)\.rs ',group)
        if not target and group.strip().startswith('Running check.rs '):
            target=(None,'routes')
        if not target or not summary(group).get('failed'):continue
        lines=group.rsplit('\nfailures:\n',1)[-1].split('\ntest result: FAILED',1)[0]
        names=sorted(set(re.findall(r'(?m)^    (\S+)$',lines)))
        assert len(names)==summary(group)['failed'],target[1]
        for case in names:
            cases[target[1]].append(case)
    return dict(cases)

def clean(text):
    for name in ['TMPDIR','CARGO_TARGET_DIR','RUST_TREE','LANE_ROOT','HOME']:
        if os.environ.get(name):
            text=text.replace(os.environ[name].rstrip('/'),'$'+name)
    return re.sub(r'(?m)[ \t]+$','',text)

def diagnostics(label,log):
    parts=[g for g in sections(log) if summary(g).get('failed') or 'error: ' in g or 'process didn\'t exit' in g]
    detail=''.join(parts) or log
    detail=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',detail)
    path=Path('oracle/failures',label+'.txt')
    path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text(clean(detail).strip()+'\n')
    return str(path)

def coverage(log,calls):
    by_case=defaultdict(Counter)
    with calls.open() as stream:
        for row in stream:
            name,entry=row.rstrip('\n').rsplit('\t',1)
            by_case[name][entry]=by_case[name].get(entry,0)+1
    entries=Counter()
    for data in by_case.values():entries.update(data)
    cases={}
    for target in sections(log):
        suite=re.match(r'\s*Running tests/(control_slice|native_control_repairs|native_controls)\.rs ',target)
        if not suite:continue
        names=re.findall(r'(?m)^test (\S+) \.\.\. (?:ok|FAILED)$',target)
        assert len(names)==summary(target)['passed']+summary(target)['failed']
        cases[suite[1]]=dict(count=len(names),observed=sum(n in by_case for n in names),
            missing=sorted(n for n in names if n not in by_case))
    return dict(calls=sum(entries.values()),entries=dict(sorted(entries.items())),suites=cases)

def analyze(work,label,adapter=True,code=None):
    log=(work/(label+'.log')).read_text()
    if code is None:code=int((work/(label+'.exit')).read_text())
    info=dict(summary(log),exit=code)
    if adapter:info.update(coverage(log,work/(label+'.calls')))
    if code:
        info.update(failures=failures(log),output=diagnostics(label,log))
    return info

def require(entries,required):
    missing=[n for n in required if entries.get(n,0)==0]
    if missing:raise ValueError('no K returns for '+str(missing))

def verify_calls(info):
    # Seed an adapter that skips an entire foreign call. Replay the same
    # trace gate after suppressing every return from each observed entry.
    required=Path('oracle/required.txt').read_text().splitlines()
    require(info['entries'],required)
    rejected=[]
    for key in required:
        trial=info['entries'].copy()
        trial.pop(key)
        try:require(trial,required)
        except ValueError:rejected.append(key)
    assert rejected==required
    return len(rejected)

def mutations(work,limit=6,reuse=(),record=None):
    def key(row):
        return tuple(row[f] for f in ['file','line','class','was','became'])
    with open('mutation-survivors.tsv') as stream:
        accepted={key(r) for r in csv.DictReader(stream,delimiter='\t') if r['reason']}
    result=dict(seed=1172,limit_per_file=limit,refused=0,survivors=[],counts={})
    for src in sorted(Path('.').glob('*.lsrk')):
        if src.name in reuse:
            count=reuse[src.name]
            survivors=[tuple(row) for row in record['result']['survivors'] if row[0]==src.name]
            assert count>0 and set(survivors)<=accepted
            result['counts'][src.name]=count
            result['survivors'].extend(survivors)
            result['refused']+=count-len(survivors)
            continue
        assert (work/'seeds'/src).read_bytes()==src.read_bytes()
        with (work/(src.stem+'.tsv')).open() as stream:
            rows=list(csv.DictReader(stream,delimiter='\t'))
        assert rows and 'unchanged copy passed' in (work/(src.stem+'.mutation.log')).read_text()
        result['counts'][src.name]=len(rows)
        for row in rows:
            if row['result']=='refused':result['refused']+=1
            else:
                assert row['result']=='SURVIVED' and key(row) in accepted,row
                result['survivors'].append(key(row))
    result['sampled']=sum(result['counts'].values())
    if reuse:
        result['reused']=dict(compiler_pin=record['compiler_pin'],revision=record['revision'],
                              command=record['command'],files=sorted(reuse),manifest='oracle/sweep.json')
    return result

def verify_vectors(work):
    out={}
    for stem in ['hooks','admit','needs']:
        path=Path('oracle',stem+'.jsonl')
        assert path.read_bytes()==(work/path.name).read_bytes(),stem
    for path in sorted(Path('oracle').iterdir()):
        if path.suffix not in ['.tsv','.jsonl']:continue
        content=path.read_bytes()
        out[path.name]=dict(rows=len(content.splitlines()),sha256=hashlib.sha256(content).hexdigest())
    return out

def bypass(work,run):
    """Build real premature returns into a scratch copy of every FFI entry."""
    source=(work/'observed.rs').read_text()
    invocations=[]
    names=[]
    for name,args in re.findall(r'pub fn (web_control_\w+|ce_drive|ce_lower|ce_rebase)\((.*?)\) -> Result',source):
        def value(item):
            kind=item.partition(': ')[2]
            if kind.startswith('&mut ['):return '&mut []'
            if kind.startswith('&['):return '&[]'
            if kind.startswith('&'):return '&Default::default()'
            return 'Default::default()'
        values=','.join(map(value,filter(None,args.split(', '))))
        prefix='evaluator::' if name.startswith('ce_') else ''
        invocations.append('let _='+prefix+'ffi::'+name+'('+values+');')
        needle='let st = unsafe { laser_'+name+'('
        assert source.count(needle)==1
        source=source.replace(needle,'if std::env::var("SKIP").as_deref()==Ok("'+name+'"){return Ok(Default::default());}\n    '+needle)
        names.append(name)
    assert len(names)>35
    src=work/'skipped.rs'
    src.write_text(source+'\nfn main(){\n'+'\n'.join(invocations)+'\n}\n')
    binary=work/'skipped'
    run('rustc','-O','--edition=2021',src,'-L',work,'-lstatic=controls','-lstatic=ce','-o',binary)
    path=work/'skipped.calls'
    rejected=0
    for name in ['',*names]:
        path.write_text('')
        run(binary,env=dict(os.environ,CONTROL_CALLS=str(path),SKIP=name))
        counts=coverage('',path)['entries']
        assert set(counts)==set(names)-{name}
        try:require(counts,names)
        except ValueError:
            assert name
            rejected+=1
    assert rejected==len(names)
    return rejected

def sites(log):
    # Compare the assertion site as well as the name. Browser helpers may
    # include nested libtest output, which is not another Cargo test.
    out={}
    for part in sections(log):
        for name,site in re.findall(r"(?m)^thread '([^']+)' (?:\(\d+\) )?panicked at (.*?\.rs:\d+:\d+):",part):
            out[name]=site
    return out

def compare_sites(original,stock,failed):
    a,b=sites(original),sites(stock)
    same=0
    exceptions={}
    for suite,names in failed.items():
        for name in names:
            if name in a and a.get(name)==b.get(name):same+=1
            else:exceptions[suite+'::'+name]=[a.get(name),b.get(name)]
    return {'same_assertion_site':same,'other_sites':exceptions}

def real_bypasses(work):
    """Replay one *actual* passing adapter test for every entry it reaches."""
    from integration import runtime
    import subprocess
    choices={}
    for label in ['assigned','private']:
        cases=defaultdict(Counter)
        for line in (work/(label+'.calls')).read_text().splitlines():
            case,name=line.rsplit('\t',1)
            cases[case][name]+=1
        for section in sections((work/(label+'.log')).read_text()):
            match=re.search(r'Running .*?\.rs \((.+)\)',section)
            if not match:continue
            for case in re.findall(r'(?m)^test (\S+) \.\.\. ok$',section):
                counts=cases.get(case,{})
                for name in counts:
                    choices[name]=min(choices.get(name,(float('inf'),)),(sum(counts.values()),case,match[1]))
    assert choices
    traces=work/'omitted'
    traces.mkdir(exist_ok=True)
    runner=str(Path('oracle/runner.sh').resolve())
    settings=runtime()
    refused={}
    for name,(_,case,binary) in sorted(choices.items()):
        calls=traces/(name+'.calls')
        calls.write_text('')
        with (traces/(name+'.log')).open('w') as f:
            trial=subprocess.run([runner,binary,'--exact',case],cwd=work/'tree/web',
                stdout=f,stderr=subprocess.STDOUT,timeout=360,
                env=dict(settings,CONTROL_CALLS=str(calls),CONTROL_OMIT=name))
        counts=coverage('',calls)['entries']
        assert counts.pop('@omitted:'+name,0)>0,(name,case)
        try:require(counts,[name])
        except ValueError:
            refused[name]=dict(case=case,exit=trial.returncode)
    assert refused.keys()==choices.keys()
    return dict(entries=len(choices),refused=len(refused),trials=refused)

def stock_match(adapter,stock):
    """Only ordinary libtest failures at the same names and sites qualify."""
    if adapter['exit']==0:return True
    if adapter['exit']!=101 or not stock or stock['exit']!=101:return False
    def names(info):
        return {(target,name) for target,items in info.get('failures',{}).items() for name in items}
    expected=names(adapter)
    return bool(expected) and len(expected)==adapter.get('failed')==stock.get('failed') and (
        expected==names(stock) and stock.get('same_assertion_site')==len(expected))
