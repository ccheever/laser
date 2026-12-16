"""An isolated Swift generation provider beside the capture static library."""
import json,os,subprocess,sys,re,hashlib
from pathlib import Path
import schema
from workspace import work
laser=os.environ['LASER']

def compile_provider():
    (work/'swift_provider.lsrk').write_text(schema.source())
    args=['build','swift_provider.lsrk','--release','--lean','--static-lib','libclipboard_swift.a','--emit-abi','swift-abi']
    text=subprocess.check_output([laser]+args,cwd=work,text=True,stderr=subprocess.STDOUT)
    match=re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',text)
    approved,total=[int(x) for x in match.groups() if x]
    return dict(command='laser '+' '.join(args),approved=approved,residual=total-approved)

def test_source():
    raw=Path('oracle/clipboard.swift.txt').read_bytes()
    return schema.source()+'\nconst AT_EXPECTED: Slice[u8]=b'+json.dumps(raw.decode())+'\n'+Path('oracle/swift_test.lsrk').read_text()

def wasm(folder):
    (folder/'swift_entry.lsrk').write_text(test_source())
    args=['build','swift_entry.lsrk','--release','--lean','--target=wasm32','-o','swift.wasm']
    subprocess.run([laser]+args,cwd=folder,check=True,stdout=subprocess.DEVNULL)
    subprocess.run(['node',os.environ['CAP_WASM'],'swift.wasm','1'],cwd=folder,check=True)
    return 'laser '+' '.join(args)

def check():
    import native_report
    os.environ['CAP_WASM']=str(Path('../oracle/wasm.js').resolve())
    (work/'expected.swift').write_bytes(Path('oracle/clipboard.swift.txt').read_bytes())
    cmd=wasm(work)
    n=native_report.run(work,os.environ,'swift_entry.lsrk',1,log='swift-native.log')
    return dict(command=native_report.command('swift_entry.lsrk'),wasm=cmd,passed=n,
                swift_bytes=(work/'expected.swift').stat().st_size)

def sweep():
    os.environ['CAP_WASM']=str(Path('../oracle/wasm.js').resolve())
    runner='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/schema_check.py'
    out=work/'swift-mutants.tsv'
    if out.exists(): out.unlink()
    args=['kmutate','provider/swift.lsrk','--root','.','--jobs','1','--max','8','--seed','1','--run',runner,'--out',str(out)]
    p=subprocess.run(args,text=True,capture_output=True)
    print(p.stdout,p.stderr,flush=True)
    if p.returncode not in [0,1] or not out.exists(): raise RuntimeError('failed Swift mutation setup')
    report=out.read_text()
    return dict(command=' '.join(args[:-1]),sha256=hashlib.sha256(test_source().encode()).hexdigest(),report=report)

if __name__=='__main__': wasm(Path.cwd())

def verified_sweep(result=None):
    import csv,io
    if result is None: result=sweep()
    assert result["sha256"]==hashlib.sha256(test_source().encode()).hexdigest()
    rows=list(csv.DictReader(io.StringIO(result['report']),delimiter='\t'))
    assert len(rows)==8
    same=[]
    for r in rows:
        if r['result']=='refused': continue
        assert (r['result'],r['line'],r['was'],r['became'])==('SURVIVED','20','start+size!=as_u32(written)','false'),r
        same.append('provider/swift.lsrk:20 frame length, see mutation-survivors.tsv')
    return dict(**result,seeded=len(rows),refused=len(rows)-len(same),equivalent=same)
