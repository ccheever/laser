"""Run on the immutable vector corpus. Cache only the exact replay graph."""
import hashlib, json, os, re, shutil, subprocess, sys
from pathlib import Path
from vectors import replay
import project

work=Path(os.environ['CAP'])
pin=os.environ['K_PIN']
units=Path('order').read_text().splitlines()

def build():
    code='\n'.join(Path(p).read_text() for p in units)
    lead=Path(os.environ['CAP_LEAD'])
    shutil.copyfile(lead/'types.lsrk','types.lsrk')
    imports=re.findall('^from .*$',code,re.M)
    code='\n'.join(imports)+'\n'+(work/'dependencies.txt').read_text()+re.sub('^from .*$', '',code,flags=re.M)
    data=Path('oracle/vectors.tsv').read_text()+Path('oracle/attach.tsv').read_text()
    data+=Path('oracle/more.tsv').read_text()
    tests=replay(data)+'\n'+Path('oracle/regressions.lsrk').read_text()
    count=len(re.findall(r'^pub fn test_at_',tests,re.M))
    Path('fault.lsrk').write_text(code+tests)
    subprocess.run([os.environ['LASER'],'build','fault.lsrk','--target=wasm32','--release','--lean','-o','fault.wasm'],check=True)
    subprocess.run(['node',lead/'oracle/wasm.js','fault.wasm',str(count)],check=True)

def sweep():
    lead=Path('..').resolve()
    os.environ['CAP_LEAD']=str(lead)
    code='\n'.join(Path(p).read_text() for p in units)
    deps=project.dependencies(code)
    (work/'dependencies.txt').write_text(deps)
    sha=hashlib.sha256((pin+code+deps).encode())
    for p in [lead/'types.lsrk',lead/'oracle/wasm.js',Path('order'),Path('oracle/vectors.tsv'),Path('oracle/replay.lsrk'),Path('oracle/attach.tsv'),
              Path('oracle/regressions.lsrk'),Path('oracle/more.tsv'),Path('oracle/vectors.py'),Path('oracle/project.py'),Path('oracle/mutate.py')]:
        sha.update(p.read_bytes())
    cache=Path('oracle/mutations.json')
    result={'sha256':sha.hexdigest(),'sweeps':{}}
    if cache.exists():
        old=json.loads(cache.read_text())
        if old['sha256']==result['sha256']: result=old
    for unit in reversed(units):
        if unit.startswith('vendor/'): continue
        if unit in result['sweeps']: continue
        report=work/(unit+'.tsv')
        if report.exists(): report.unlink()
        runner='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py test'
        cmd=['kmutate',unit,'--root','.','--jobs','1','--max','8','--seed','1','--run',runner,'--out',str(report)]
        p=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(unit,p.stdout[-500:],flush=True)
        if p.returncode not in (0,1) or not report.exists(): raise RuntimeError(p.stdout[-1500:])
        result['sweeps'][unit]=dict(command=' '.join(cmd[:-1]),report=report.read_text(),summary=p.stdout[-450:])
        cache.write_text(json.dumps(result,indent=2)+'\n')
    return result

if __name__=='__main__':
    if sys.argv[1:]==['test']: build()
    else: sweep()
