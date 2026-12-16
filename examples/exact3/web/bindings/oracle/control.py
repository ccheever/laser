"""Rerun failed cases only on the original packages in the restored tree."""
import json, os, re, shlex, subprocess, sys
from pathlib import Path
from stage import work, tree, rust
sys.path.insert(0,'../oracle')
from controls import errors,location_differences

def environment():
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'test'),RUST_TEST_THREADS='2',
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    runner=['sandbox-exec','-p','(version 1)(allow default)(deny network*)'] if sys.platform=='darwin' else [sys.executable,'-B','../oracle/offline.py']
    return env,runner

def clean(s):
    for key in ('TMPDIR','RUST_TREE','CARGO_TARGET_DIR','HOME'):
        if os.getenv(key): s=s.replace(os.environ[key],'$'+key)
    return '\n'.join(line.rstrip() for line in s.splitlines())

def diagnostics(package,text):
    parts=re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',text)[1:]
    counts=[0,0,0]
    failed=[]
    for part in parts:
        matches=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
        if matches:
            counts=[x+int(y) for x,y in zip(counts,matches[-1])]
        if not matches or int(matches[-1][1]):
            start=part.find('\nfailures:\n')
            failed.append(part.splitlines()[0]+'\n'+part[start:] if start>=0 else part)
    return counts,''.join(failed) or text[-12000:]

def save(package,output):
    path=Path('oracle')/(package+'.txt')
    path.write_text(clean(output).rstrip()+'\n')
    return str(path)

def matrix_pair(env,runner):
    """Use the matrix's own fixture reader and publisher in a separate Cargo target."""
    file=tree/'web/tests/bindings_matrix_probe.rs'
    assert not file.exists()
    cmd=runner+['cargo','test','--offline','--locked','--manifest-path',str(tree/'Cargo.toml'),
                '-p','exact-static-web','--test','bindings_matrix_probe','--','--exact','bindings_matrix_pair','--nocapture']
    try:
        file.write_bytes((rust/'web/tests/mechanism_matrix.rs').read_bytes()+Path('oracle/matrix.rs').read_bytes())
        trials=[]
        for _ in range(10):
            p=subprocess.run(cmd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            m=re.search(r'PAIR (\d+)/10',p.stdout)
            ok=p.returncode==0 and m and m[1]=='10'
            trials.append(dict(exit=p.returncode,passed=int(m[1]) if m else 0,
                               output=clean(m[0] if ok else p.stdout[-2200:])))
            if not m: break
    finally:
        file.unlink(missing_ok=True)
    count=sum(t['passed'] for t in trials)
    print('Isolated matrix',count,'of 100',flush=True)
    return dict(command=clean(shlex.join(cmd)),exit=int(any(t['exit'] for t in trials)),
                passed=count,trials=trials)

def compare():
    env,runner=environment()
    report={}
    for name in ['build.rs','src/lib.rs','src/bindings.rs','src/expr.rs','src/binding_elide.rs',
                 'src/binding-stops.rs','src/binding-constants.rs','src/binding-members.rs','src/binding-styles.rs']:
        assert (tree/'web'/name).read_bytes()==(rust/'web'/name).read_bytes()
    for package in ['exact-static-web','exact-web-routes-check']:
        prior=(work/(package+'.log')).read_text()
        failed=errors(prior)
        if not failed: continue
        targets=sorted(set(re.findall(r'-p '+package+r' (--lib|--test [\w-]+)`',prior)))
        assert targets
        cmd=runner+['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(tree/'Cargo.toml'),
                    '-p',package,*' '.join(targets).split(),'--','--exact',*sorted(failed)]
        print('Stock',package,len(failed),flush=True)
        log=work/('stock-'+package+'.log')
        with log.open('w') as f:
            code=subprocess.run(cmd,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
        output=log.read_text()
        stock=errors(output)
        counts,detail=diagnostics(package,output)
        report[package]=dict(command=clean(shlex.join(cmd)),exit=code,
            passed=counts[0],failed=counts[1],ignored=counts[2],linked=len(failed),stock=len(stock),
            only_linked=sorted(failed-stock),only_stock=sorted(stock-failed),
            location_differences=location_differences(prior,output),output=save('stock-'+package,detail))
        if package=='exact-static-web': report[package]['isolated_pair']=matrix_pair(env,runner)
        Path('stock.json').write_text(json.dumps(report,indent=2)+'\n')
        print('Only linked',sorted(failed-stock),'Only stock',sorted(stock-failed),flush=True)
    return report

if __name__=='__main__':
    compare()

def compare_suites(linked,stock):
    """A passing comparison still records the two unmodified suite exits."""
    def values(path):
        parts=re.split(r'(?m)^---- (\S+) stdout ----$',Path(path).read_text())
        return {case:re.findall(r'(?m)^ +(?:left|right): .*$',body)
                for case,body in zip(parts[1::2],parts[2::2])}
    if linked['isolated_pair']['exit'] or linked['isolated_pair']['passed']!=100:
        raise RuntimeError('incomplete linked publication pair')
    for package in ('exact-static-web','exact-web-routes-check'):
        result=linked[package]
        if not result['passed']: raise RuntimeError('empty suite: '+package)
        if not result['exit'] and not result['failed']: continue
        if not result['failed'] or package not in stock:
            raise RuntimeError('unexplained suite failure: '+package)
        control=stock[package]
        if (result['exit']!=control['exit'] or result['failed']!=control['failed']
            or result['failed']!=control['linked'] or control['linked']!=control['stock']
            or control['only_stock'] or control['only_linked'] or control['location_differences']):
            raise RuntimeError('stock and linked failures differ: '+package)
        a,b=values(result['output']),values(control['output'])
        if len(a)!=result['failed'] or a!=b:
            raise RuntimeError('different failure names or assertion values: '+package)
        if package=='exact-static-web':
            pair=control['isolated_pair']
            if pair['exit'] or pair['passed']!=100:
                raise RuntimeError('incomplete stock publication pair')
    return 'matched_stock'
