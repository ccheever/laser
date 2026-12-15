from pathlib import Path
import hashlib, json, os, shutil, subprocess


def host_cases(work, tree, lean):
    src=tree/'host/macos'
    for kind in ['stock','swift']:
        (work/kind).mkdir()
    shutil.copyfile(src/'src/launch.rs',work/'stock/launch.rs')
    shutil.copyfile(src/'swift/Launch.swift',work/'swift/Launch.swift')
    shutil.copyfile('oracle/host_cases.rs',work/'host_cases.rs')
    shutil.copyfile('oracle/adapter/order.rs',work/'order.rs')
    shutil.copyfile('oracle/adapter/sources.rs',work/'sources.rs')
    subprocess.run(['rustc','--edition=2021','-O','host_cases.rs','-Lnative=.','-lstatic=mac'],cwd=work,check=True)
    data=hashlib.shake_256(b'host-macos digest v1').digest(1048577)
    raw=subprocess.run(['./host_cases'],cwd=work,input=data,stdout=subprocess.PIPE,check=True)
    summary,*lines=raw.stdout.decode().splitlines()
    count,protocol=map(int,summary.split())
    assert len(lines)==118 and count+protocol==19
    for row in lines:
        n,chunk,digest=row.split()
        assert digest==hashlib.sha256(data[:int(n)]).hexdigest(),(n,chunk)
    samples=[]
    for row in subprocess.check_output(['./host_cases','scale'],cwd=work,text=True).splitlines():
        method,n,stock,k=row.split()
        samples.append(dict(method=method,count=int(n),rust_ns=int(stock),k_ns=int(k)))
    assert {s['method'] for s in samples}=={'validate','order'}
    result=dict(scale=samples,command='./check.sh host',compiler=os.environ['LASER_PIN'],rust=os.environ['EXACT3_PIN'],
                ir_hash=lean['ir_hash'],launch=count,invalid_path_protocol=protocol,stream=len(lines),max_bytes=len(data))
    print(result,flush=True)
    Path('host-evidence.json').write_text(json.dumps(result,indent=2)+'\n')
