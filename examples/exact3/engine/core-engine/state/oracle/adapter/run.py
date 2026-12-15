import json,os,re,subprocess,shutil
from pathlib import Path
from adapter.patch import install
from reference import workspace

def integrated(rust,tmp):
    result = run_tests(rust,tmp)
    (tmp/'integrated.json').write_text(json.dumps(result,indent=2))
    return result

def run_tests(rust,tmp):
    os.environ['CE_STATE_ABI']=str(tmp)
    root=workspace(rust,tmp/'reference')
    result={'passed':False,'packages':{},'commands':[]}

    def cargo(name,cmd,cwd=root,blocked=False,targets=None):
        path=tmp/(name+'.log')
        print(name,cmd,flush=True)
        result['commands'].append(name+' '+cmd)
        with path.open('w') as log:
            p=subprocess.run(cmd.split(),cwd=cwd,stdout=log,stderr=subprocess.STDOUT)
        text=path.read_text()
        if blocked and p.returncode:
            marker='error[E0063]: missing field `clipboard` in initializer of `Links`'
            if marker in text and 'core-link/tests/fixtures/body.expr:1:1' in text and text.count('error[E')==1:
                msg=text[text.index(marker):].split('For more information')[0].strip()
                result[name]=dict(exit=p.returncode,output=msg)
                print(msg,flush=True)
                return False
        matches=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
        if targets is not None:
            assert len(matches)==len(targets), text[-1200:]
        failures=sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',text,re.M))
        summary=dict(passed=sum(int(a) for a,b,c in matches),failed=sum(int(b) for a,b,c in matches),
                     ignored=sum(int(c) for a,b,c in matches))
        assert matches and summary['failed']==len(failures), text[-1200:]
        result['packages'][name]=summary
        print(summary,flush=True)
        if p.returncode:
            print(text[-1200:])
            marker='lake build: No such file or directory (os error 2)'
            if targets and failures and all(x.startswith('oracle::') for x in failures) and marker in text:
                summary.update(exit=p.returncode,cases=failures,
                    output=next(line for line in text.splitlines() if marker in line))
                return False
            p.check_returncode()
        return True

    cmd='cargo test --offline --locked -p exact-core-engine'
    stock=cargo('stock',cmd+' --test contract',blocked=True)
    assert root==install(rust,tmp)
    cargo('worker','cargo test --offline --locked -p exact-engine-worker')
    cargo('unit',cmd+' --lib')
    if cargo('integrated',cmd,blocked=True):
        result['passed']=True
        return result
    assert not stock
    # Exercise every integration target that does not depend on the stale fixture.
    tests=sorted((root/'engine/core-engine/tests').glob('*.rs'))
    names=[p.stem for p in tests if p.stem!='contract']
    assert names
    result['original_targets']=len(names)
    cargo('original_fixtures',cmd+' --no-fail-fast'+''.join(' --test '+n for n in names),targets=names)
    examples=root/'engine/core-engine/examples'
    examples.mkdir(exist_ok=True)
    regen=examples/'ce_regen.rs'
    shutil.copyfile('oracle/regen.rs',regen)
    command='cargo run --offline --locked -p exact-core-engine --example ce_regen'
    result['commands'].append(command)
    data=subprocess.check_output(command.split(),cwd=root)
    assert b'clipboard:' in data
    regen.unlink()
    fixture=root/'engine/core-link/tests/fixtures/body.expr'
    original=fixture.read_bytes()
    try:
        fixture.write_bytes(data)
        cargo('regenerated_contract',cmd+' --test contract')
    finally:
        fixture.write_bytes(original)
    return result

if __name__=='__main__':
    integrated(Path(os.environ['RUST_TREE']),Path(os.environ['TMPDIR']))
