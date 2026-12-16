from pathlib import Path
import hashlib, json, os, shutil, subprocess
from faults import instrument_abi


def order_control(work):
    # Run the same assertion against the actual adapter and audit mutant Z.
    # Only instrument the order binding, leaving the timed run uninstrumented.
    shutil.copyfile('oracle/order_check.rs',work/'order_check.rs')
    abi=(work/'abi/mac.rs').read_text()
    (work/'host_abi.rs').write_text(instrument_abi(abi, order_only=True))
    build=['rustc','--edition=2021','-O','host_cases.rs','-Lnative=.','-lstatic=mac']
    subprocess.run(build,cwd=work,check=True)
    control=subprocess.run(['./host_cases','order'],cwd=work,capture_output=True)
    if control.returncode:
        if b'ordered bypassed mac_launch_order' in control.stderr:
            print('ordered bypassed mac_launch_order',flush=True)
            raise SystemExit(2)
        raise RuntimeError(control.stderr)
    calls=int(control.stdout)
    def sources(binary,reverse=False):
        env=os.environ.copy()
        env.pop('MAC_REVERSE_ORDER',None)
        if reverse:env['MAC_REVERSE_ORDER']='1'
        return subprocess.run(['./'+binary,'sources'],env=env,cwd=work,capture_output=True)
    measured=[]
    for reverse in (False,True):
        actual=sources('host_cases',reverse)
        if actual.returncode:
            print(actual.stderr.decode(),flush=True)
            raise SystemExit(2)
        measured.append(int(actual.stdout))
    src=work/'sources.rs'
    original=src.read_text()
    site='crate::adapter::ordered(std::mem::take(&mut files))'
    assert original.count(site)==1
    exits=[]
    for discard,reason in [(False,b'bypassed'),(True,b'discarded')]:
        replacement='{let mut f='+ (site if discard else 'std::mem::take(&mut files)') +';f.sort();f}'
        src.write_text(original.replace(site,replacement))
        subprocess.run([*build,'-o','sources-sort'],cwd=work,check=True)
        trial=sources('sources-sort',discard)
        assert trial.returncode and b'launch sources '+reason+b' mac_launch_order' in trial.stderr,trial
        exits.append(trial.returncode)
    src.write_text(original)
    (work/'order.rs').write_text("""
pub(crate) fn ordered(mut paths: Vec<std::path::PathBuf>) -> Vec<std::path::PathBuf> {
    paths.sort();
    paths
}
""")
    subprocess.run([*build,'-o','rust-sort'],cwd=work,check=True)
    bypass=subprocess.run(['./rust-sort','order'],cwd=work,capture_output=True)
    assert bypass.returncode and b'ordered bypassed mac_launch_order' in bypass.stderr
    shutil.copyfile('oracle/adapter/order.rs',work/'order.rs')
    (work/'host_abi.rs').write_text(abi)
    return dict(checked_returns=calls, rust_sort_exit=bypass.returncode,
                source_returns=measured,source_sort_exit=exits[0],source_discard_exit=exits[1])



def host_cases(work, tree, lean):
    src=tree/'host/macos'
    for kind in ['stock','swift']:
        (work/kind).mkdir()
    shutil.copyfile(src/'src/launch.rs',work/'stock/launch.rs')
    shutil.copyfile(src/'swift/Launch.swift',work/'swift/Launch.swift')
    shutil.copyfile('oracle/host_cases.rs',work/'host_cases.rs')
    shutil.copyfile('oracle/adapter/launch_windows.rs',work/'launch_windows.rs')
    shutil.copyfile('oracle/adapter/order.rs',work/'order.rs')
    shutil.copyfile('oracle/adapter/sources.rs',work/'sources.rs')
    order=order_control(work)
    subprocess.run(['rustc','--edition=2021','-O','host_cases.rs','-Lnative=.','-lstatic=mac'],cwd=work,check=True)
    data=hashlib.shake_256(b'host-macos digest v1').digest(1048577)
    raw=subprocess.run(['./host_cases'],cwd=work,input=data,stdout=subprocess.PIPE,check=True)
    summary,*lines=raw.stdout.decode().splitlines()
    count,protocol=map(int,summary.split())
    assert len(lines)==118 and count+protocol==19
    for row in lines:
        n,chunk,digest=row.split()
        assert digest==hashlib.sha256(data[:int(n)]).hexdigest(),(n,chunk)
    windows=int(subprocess.check_output(['./host_cases','windows'],cwd=work))
    assert windows==97
    samples=[]
    for row in subprocess.check_output(['./host_cases','scale'],cwd=work,text=True).splitlines():
        method,n,stock,k=row.split()
        samples.append(dict(method=method,count=int(n),rust_ns=int(stock),k_ns=int(k)))
    assert {s['method'] for s in samples}=={'validate','order'}
    result=dict(window_cases=windows,order=order,scale=samples,command='./check.sh host',compiler=os.environ['LASER_PIN'],rust=os.environ['EXACT3_PIN'],
                ir_hash=lean['ir_hash'],launch=count,invalid_path_protocol=protocol,stream=len(lines),max_bytes=len(data))
    print(result,flush=True)
    Path('host-evidence.json').write_text(json.dumps(result,indent=2)+'\n')
