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
        Path('stock.json').write_text(json.dumps(report,indent=2)+'\n')
        print('Only linked',sorted(failed-stock),'Only stock',sorted(stock-failed),flush=True)
    return report

if __name__=='__main__':
    compare()
