import schedule
import replay,shutil,os,sys,re,subprocess,json,platform
from pathlib import Path
w=Path(os.environ["W"])
root=Path.cwd()
laser=os.environ["LASER"]
def run(*args,cwd=w,native=False):
    env=os.environ.copy()
    if native and env.get("AT_SDKROOT"):
        env["SDKROOT"]=env["AT_SDKROOT"]
    p=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env=env)
    if p.returncode:
        raise RuntimeError((args,p.stdout[-4000:]))
    return p.stdout

def source():
    for path in Path('vendor/base').glob('*.lsrk'): shutil.copyfile(path,w/path.name)
    body=''.join(Path(f).read_text()+'\n' for f in Path('order').read_text().splitlines())

    return '\n'.join(sorted(body.splitlines(),key=lambda line:not line.startswith("from ")))+'\n'

def tests():
    yield from schedule.queues()
    yield from replay.cases()
    yield Path("oracle/state.lsrk").read_text()
    for i,row in enumerate(Path('oracle/jobs.tsv').read_text().splitlines()):
        c,s,n=row.split('\t')
        yield f'pub fn test_job_{i}() -> bool:\n\treturn at_catalogue_jobs(cores: {c}, value: b"{s}")=={n}\n'

def suite():
    cases=list(tests())
    count=''.join(cases).count('pub fn test_')
    (w/'replay.lsrk').write_text(source()+''.join(cases))
    log=run(laser,'test','replay.lsrk',native=True)
    print(log[-400:],flush=True)
    assert f'{count}/{count} passed' in log and '3-arm parity' in log
    return count

def build():
    (w/'catalogue.lsrk').write_text(source())
    log=run(laser,'build','catalogue.lsrk','--lean','--release','--static-lib','libcatalogue.a','--emit-abi','abi',native=True)
    print(log[-700:],flush=True)
    m=re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',log)
    good,total=[int(s) for s in m.groups() if s]
    return dict(command='laser build catalogue.lsrk --lean --release --static-lib libcatalogue.a --emit-abi abi',approved=good,residual=total-good)

if __name__=='__main__':
    if 'replay' in sys.argv:
        suite()
        sys.exit()
    run('rustc',root/'oracle/isolated.rs','-o','isolated')
    actual=run(w/'isolated')
    assert actual==Path('oracle/jobs.tsv').read_text()
    report=dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],rustc=run('rustc','--version').strip(),host=platform.platform(),lean=build(),replay=dict(command='laser test replay.lsrk',passed=suite()))
    run("rustc","--edition=2021","--cfg","compare","-O",root/"oracle/isolated.rs","-L",w,"-lstatic=catalogue","-o","compare")
    report["generated_jobs"]=int(run(w/"compare"))
    if "bench" in sys.argv: subprocess.run([sys.executable,"-B","oracle/bench.py"],check=True)
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
def wasm():
    tests_text=''.join(tests())
    count=tests_text.count('pub fn test_')
    (w/'portable.lsrk').write_text(source()+tests_text.replace("pub fn test_", "@export_abi\npub fn test_"))
    cmd=['build','portable.lsrk','--lean','--release','--target=wasm32','-o','portable.wasm']
    log=run(laser,*cmd,native=True)
    passed=int(run('node',root/'oracle/wasm.js',str(count)))
    assert passed==count
    good,total=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    return dict(command="laser "+" ".join(cmd),approved=good,residual=total-good,replay=f"node oracle/wasm.js {count}",passed=passed)
