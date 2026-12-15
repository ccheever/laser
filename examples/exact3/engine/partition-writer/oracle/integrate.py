"""Drive the stock example and replace only non-test Rust bodies in scratch."""
from stock import reset,overlay,crate,base,tree,P
from adapter.install import install
import subprocess,re,os,tempfile,csv

def execute(cmd,name,commands):
    commands.append(cmd.replace(str(base),'$BUILD'))
    log=base/f'{name}.log'
    with log.open('w') as stream:
        status=subprocess.call(cmd.split(),cwd=overlay,stdout=stream,stderr=subprocess.STDOUT)
    output=log.read_text()
    if status:
        print(output[-4000:])
        raise RuntimeError(log)
    return output

def counts(output):
    # Child tests for unwind and cwd intentionally run only one filtered test.
    matches=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; 0 measured; 0 filtered out',output)
    assert matches,output[-500:]
    return dict(passed=sum(int(p) for p,_ in matches),ignored=sum(int(i) for _,i in matches),
                suites=[int(p) for p,_ in matches])

def device(label,commands):
    with tempfile.TemporaryDirectory(dir=base) as directory:
        cmd='cargo run --offline --locked -p exact-partition-writer --example device_worker -- '
        execute(cmd+directory+'/notes',label,commands)
        commands[-1]=cmd+'$FRESH/notes'

def verify():
    count=0
    for row in csv.DictReader(P('coverage.csv').open()):
        if row['kind']!='test':continue
        rel=row['rust_path']
        assert (tree/rel).read_bytes()==(overlay/rel).read_bytes(),rel
        count+=1
    assert count==22
    return count

def integrate(commands,extended=True):
    reset()
    device('original-device',commands)
    install(crate,base)
    results={'unchanged_test_files':verify()}
    for package in ['exact-partition-writer','exact-origin-start']:
        cmd=f'cargo test --locked --offline -p {package} -- --test-threads=2'
        results[package]=counts(execute(cmd,package,commands))
        assert results[package]['passed']>0
        print(package,results[package],flush=True)
    device('k-device',commands)
    results['device_runs']=2
    if extended:
        cmd='cargo test --locked --offline --release -p exact-partition-writer --lib -- --ignored --test-threads=2'
        out=execute(cmd,'extended',commands)
        n=int(re.findall(r'test result: ok\. (\d+) passed; 0 failed;',out)[-1])
        assert n==results['exact-partition-writer']['ignored']
        results['extended']=n
        print('extended',n,flush=True)
    return results

if __name__=='__main__':integrate([])
