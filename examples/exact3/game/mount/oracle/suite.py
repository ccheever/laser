from pathlib import Path
import re,json,os,subprocess as sp
import build,capture,vectors,harvest,wasm

def source():
    root=Path.cwd()
    tests=root/'oracle'
    return '\n'.join([build.api(),(tests/'endpoints.lsrk').read_text(),
                     ''.join(vectors.forecast(root)),
                     ''.join(harvest.ledger_cases(tests)),
                     capture.drive_case(root),(tests/'branches.lsrk').read_text()])

def check(tmp):
    data=source()
    (tmp/'suite.lsrk').write_text(data)
    laser=os.environ["LASER"]
    v=json.loads(sp.check_output([laser,"verify","suite.lsrk","--lean","--json"],cwd=tmp))
    assert v["ok"] and v["lean_certify_ok"] and v["verification_mode"]=="lean4"
    (tmp/'lean.json').write_text(json.dumps(v))
    run=sp.run([laser,"test","suite.lsrk"],text=True,stdout=sp.PIPE,stderr=sp.STDOUT,cwd=tmp)
    (tmp/'parity').write_text(run.stdout)
    print(run.stdout[-1500:],flush=True)
    run.check_returncode()
    count,total=map(int,re.search(r"3-arm parity test suite.lsrk: (\d+)/(\d+) passed",run.stdout).groups())
    assert count==total and count>0
    assert wasm.wasm(tmp,data)==count
    approved,sites=map(int,re.search(r'LEAN (\d+)/(\d+)',(tmp/'wasm.log').read_text()).groups())
    return dict(native_three_arm=count,wasm_passed=count,wasm_lean=dict(approved=approved,residual=sites-approved),
                native_lean=dict(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites']))
if __name__=='__main__':
    tmp=Path(os.environ['TMPDIR'])
    (tmp/'suite.json').write_text(json.dumps(check(tmp)))
