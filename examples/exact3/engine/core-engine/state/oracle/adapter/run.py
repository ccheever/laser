import os,re,subprocess,shutil
from pathlib import Path
from adapter.patch import install
from reference import workspace

def integrated(rust,tmp):
    os.environ['CE_STATE_ABI']=str(tmp)
    root=workspace(rust,tmp/'reference')
    result={'passed':False,'packages':{},'commands':[]}

    def cargo(name,cmd,cwd=root,blocked=False):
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
        if p.returncode:
            print(text[-3000:])
            p.check_returncode()
        matches=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',text)
        assert matches
        result['packages'][name]=dict(passed=sum(int(a) for a,b in matches),ignored=sum(int(b) for a,b in matches))
        print(result['packages'][name],flush=True)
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
        cargo('regenerated',cmd+' --test *')
    finally:
        fixture.write_bytes(original)
    return result

if __name__=='__main__':
    import json
    tmp=Path(os.environ['TMPDIR'])
    result=integrated(Path(os.environ['RUST_TREE']),tmp)
    (tmp/'integrated.json').write_text(json.dumps(result,indent=2))
