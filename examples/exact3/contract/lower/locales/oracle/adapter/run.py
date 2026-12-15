from pathlib import Path
from install import install
import os,json,re,subprocess,shutil,sys
work=Path.cwd()
overlay=work/'exact3'
if not overlay.exists():
    shutil.copytree(os.environ['RUST_TREE'],overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
lower=overlay/'contract/lower/src'
if (lower/'locales_projection.rs').exists():
    shutil.copytree(Path(os.environ['RUST_TREE'])/'contract/lower/src',lower,dirs_exist_ok=True)
install(lower)
flags=f'-L dependency={work} --extern cl_ffi={work}/libcl_ffi.rlib'
env=dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags,RUST_TEST_THREADS='2',ORIGIN_MODEL_SEED='1245')
checks={}
def suite(name,*args):
    log=work/(name+'.log')
    trace=work/(name+'.trace')
    if trace.exists():shutil.rmtree(trace)
    trace.mkdir()
    cmd=['cargo','test','--offline','--locked','-p',*args]
    print(' '.join(cmd),flush=True)
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=overlay,env=dict(env,CL_LOCALES_TRACE=str(trace)),stdout=f,stderr=subprocess.STDOUT)
    if p.returncode:
        print(log.read_text()[-3800:],flush=True)
        return False
    rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log.read_text())
    passed,failed,ignored=[sum(map(int,col)) for col in zip(*rows)]
    modules=sorted(f.name for f in trace.iterdir())
    checks[name]=dict(command=' '.join(cmd),passed=passed,failed=failed,ignored=ignored,modules=modules)
    print(checks[name],flush=True)
    return passed>0 and (name not in ['lower','dependent'] or bool(modules))
ok=suite('lower','contract-lower')
if not ok and 'could not compile' in (work/'lower.log').read_text():sys.exit(1)
ok=suite('dependent','exact-engine-origin') and ok
ok=suite('width','contract-lower','--test','operand_limits','--','--ignored','--test-threads=1') and ok
ok=suite('sessions','exact-engine-origin','--test','origin_model','--','--ignored','--test-threads=1') and ok
if not ok:sys.exit(1)
(work/'integration.json').write_text(json.dumps(checks))
