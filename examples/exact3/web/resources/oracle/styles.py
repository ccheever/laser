"""Independent style prefix module, joined through the lead's shared Parts."""
from pathlib import Path as P
import csv, hashlib, json, os, shutil, subprocess
import check

work=check.work
root=P('style')
src=root/'prefix.lsrk'
cases=root/'tests/cases.lsrk'
shared=P('../shared')
providers=[shared/'style_parts.lsrk',shared/'file_map.lsrk']
out=P('oracle/mutations/prefix.tsv')
pins=out.with_suffix('.json')

def receipt():
    files=[src,cases,*providers,P('oracle/styles.py'),P('oracle/pilot.py'),P('oracle/pilot.rs'),out]
    return dict(pin=os.environ['K_PIN'],sha256={str(f):hashlib.sha256(f.read_bytes()).hexdigest() for f in files})

def stage():
    d=work/'styles'
    d.mkdir(exist_ok=True)
    for file in [src,*providers]: shutil.copy(file,d)
    (d/'all.k').write_bytes(cases.read_bytes())
    (d/'fast.k').write_text(cases.read_text().split('pub fn test_web_resources_css_limits')[0])
    return d

def sweep():
    if pins.exists() and out.exists() and json.loads(pins.read_text())==receipt(): return
    d=stage()
    env=dict(os.environ,STYLE_STAGE=str(d),STYLE_PILOT=str(work/'pilot'))
    prefix=('if [ -n "$RESOURCE_SHELL_ENV" ]; then . "$RESOURCE_SHELL_ENV"; fi; '
            'mkdir -p oracle/adapter && touch oracle/adapter/siblings.lsrk && '
            'exec "$STYLE_PILOT" "$STYLE_STAGE" ')
    tmp=d/'results.tsv'
    tmp.unlink(missing_ok=True)
    subprocess.run(['kmutate',src,'--root',root,'--max','40','--jobs','2','--timeout','1200','--seed','1',
                    '--fast',prefix+'fast.k','--run',prefix+'all.k','--out',tmp],env=env)
    shutil.copyfile(tmp,out)
    pins.write_text(json.dumps(receipt(),indent=2)+'\n')
    validate()

def validate():
    assert receipt()==json.loads(pins.read_text()),'rerun ./check.sh audit style/prefix.lsrk'
    faults=list(csv.DictReader(out.read_text().splitlines(),delimiter='\t'))
    assert faults
    for f in faults:
        if f['result']=='refused': continue
        rows=csv.DictReader(P('mutation-survivors.tsv').read_text().splitlines(),delimiter='\t')
        assert f['result']=='SURVIVED' and any(all(r[k]==f[k] for k in ('file','line','was','became')) for r in rows),f
    return dict(seeded=len(faults),refused=sum(f['result']=='refused' for f in faults))

def prove():
    d=stage()
    path=d/src.name
    report={}
    for target in ['native64','wasm32']:
        result=json.loads(check.run(check.laser,'verify',path,'--target='+target,'--lean','--json'))
        assert result['ok'] and result['lean_certify_ok'] and result['verification_mode']=='lean4'
        n=result['lean_approved_sites']
        report[target]=dict(approved=n,residual=result['lean_total_sites']-n)
    check.run(check.laser,'build',path,'--release','--lean','--emit-abi',d,'--static-lib',d/'libprefix.a')
    check.run(check.laser,'build',path,'--release','--lean','--target=wasm32','-o',d/'prefix.wasm')
    test=d/'cases.lsrk'
    test.write_bytes(path.read_bytes()+b'\n'+cases.read_bytes())
    result=check.laser_test(test,2)
    assert result['arms']==['native-o3','native-asan-ubsan','pilot'] and result['passed']==2
    report.update(passed=result['passed'],arms=result['arms'])
    check.run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','resource_styles',
              '-L','native='+str(d),'-l','static=prefix',d/'prefix.rs','-o',work/'libresource_styles.rlib')
    report['audit']=validate()
    return report

if __name__=='__main__':
    import sys
    if 'sweep' in sys.argv: sweep()
    else: print(json.dumps(prove()))
