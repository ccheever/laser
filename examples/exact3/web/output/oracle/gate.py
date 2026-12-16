"""Compare the mixed run's failures, by test name, with the unmodified crate
run on the same machine (WORKAROUNDS item 7). The check passes when every
test that fails with K also fails, by name, on stock Rust."""
import os, re, shutil, subprocess, sys, json
from pathlib import Path
from integration import cargo_path

def failures(text):
    out=set()
    for section in re.split(r'(?m)(?=^ *Running |^ *Doc-tests )',text):
        if section.lstrip().startswith('Doc-tests'): target='--doc'
        else:
            m=re.match(r' *Running (\S+(?: \S+)?) \(([^)]+)\)',section)
            if not m: continue
            if m[1].startswith('unittests'): target='--lib' if m[1].endswith('lib.rs') else '--bins'
            # Cargo names an integration test after its file (cold-entries.rs is
            # cold-entries); a target with its own path keeps its binary name.
            elif m[1].startswith('tests/'): target='--test='+m[1][len('tests/'):-len('.rs')]
            else: target='--test='+re.sub(r'-[0-9a-f]+$','',m[2].rsplit('/',1)[-1])
        # A fixture can print a nested libtest report; the top-level list is last.
        blocks=re.findall(r'(?m)^failures:\n((?:    [^\n]+\n)+)',section)
        for name in (blocks[-1].splitlines() if blocks else []):
            out.add((target,name.strip()))
    return out

def stock_tree(rust,work):
    stock=work/'stock'
    if stock.exists(): shutil.rmtree(stock)
    shutil.copytree(rust,stock,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    return stock

def compare(package,mixed_log,stock,work):
    failed=failures(Path(mixed_log).read_text(errors='replace'))
    result=dict(mixed_failed=len(failed))
    if not failed:
        result.update(stock_failed=0,mixed_only=[])
        return result
    prefix=(['sandbox-exec','-p','(version 1)(allow default)(deny network* (local ip) (remote ip))']
            if sys.platform=='darwin' else ['python3',str(Path('oracle/offline.py').resolve())])
    env=dict(os.environ,PATH=cargo_path(work),CARGO_NET_OFFLINE='true',
             NODE_OPTIONS='--require="'+str(Path('oracle/tempdir.cjs').resolve())+'"')
    seen=set()
    log=work/f'stock-{package}.log'
    with log.open('w') as out:
        for target in sorted({t for t,_ in failed}):
            names=sorted(n for t,n in failed if t==target)
            cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,target,'--','--test-threads=2','--exact',*names]
            code=subprocess.run(prefix+cmd,cwd=stock,env=env,stdout=out,stderr=subprocess.STDOUT).returncode
            print(package,target,len(names),'stock exit',code,flush=True)
    seen=failures(log.read_text(errors='replace'))
    mixed_only=sorted('/'.join(k) for k in failed-seen)
    result.update(stock_failed=len(seen&failed),mixed_only=mixed_only)
    return result

def gate(rust,work,report):
    stock=stock_tree(rust,work)
    report['failure_gate']={}
    for package in report['integrated']:
        report['failure_gate'][package]=compare(package,work/(package+'.log'),stock,work)
    report['commands'].append('python3 -B oracle/gate.py')
    return all(not r['mixed_only'] for r in report['failure_gate'].values())

if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    report=json.loads(Path('evidence.json').read_text())
    print(gate(Path(os.environ['RUST_TREE']),work,report))
    print(json.dumps(report['failure_gate'],indent=2))
