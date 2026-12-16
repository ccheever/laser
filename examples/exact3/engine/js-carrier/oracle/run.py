"""Rebuild the native library and check committed differential inputs."""
import json, os, platform, re, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
oracle = root/'oracle'
env = os.environ
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'full'
work = Path(env['CARGO_TARGET_DIR'])/'js-carrier-check'
work.mkdir(parents=True,exist_ok=True)
if mode=='sample':
    tmp = tempfile.TemporaryDirectory(dir=work)
    work = Path(tmp.name)
env['JC_WORK'] = str(work)
env['TMPDIR'] = str(work)
commands = []
def call(*args):
    args = list(map(str,args))
    commands.append(' '.join(args).replace(str(work),'$WORK').replace(str(root),'$ROOT').replace(laser,'laser'))
    p = subprocess.run(args,cwd=work,text=True,stdout=subprocess.PIPE)
    if p.returncode:
        print(commands[-1],p.stdout[-3000:],flush=True)
        raise SystemExit(p.returncode)
    return p.stdout

from clock import tests
def replay(text):
    (work/'replay.lsrk').write_text(text)
    report=json.loads(call(laser,'test','replay.lsrk','--target=native64','--json'))
    assert report['ok'] and report['passed']==text.count('fn test_')
    assert len(report['entries'])==1 and report['entries'][0]['status']=='complete'
    assert report['entries'][0]['path']=='replay.lsrk'
    return report['passed']

from join import source
from harvest import render,harvest
names=['deadline','carrier','messages','frame','account']
src=source(names)
if mode=='sample':
    replay(src+'\n'+tests())
    sys.exit()
pins=call(laser,'--version').strip()
assert 'git='+env['K_PIN'] in pins
e=dict(compiler=pins, reference=env['EXACT3_PIN'], host=platform.platform(),
       rustc=call('rustc','--version').strip(), commands=commands, rungs={})
(work/'jc.lsrk').write_text(src)
lean={}
for target in ['native64','wasm32']:
    flags=['jc.lsrk','--target='+target,'--lean']
    check=json.loads(call(laser,'verify',*flags,'--json'))
    assert check['ok'] and check['lean_certify_ok']
    count=check['lean_approved_sites']
    lean[target]=dict(approved=count,residual=check['lean_total_sites']-count)
    if target=='native64':
        call(laser,'build',*flags,'--release','--emit-abi','.')
        call('clang','-O3','-ffp-contract=off','-c','jc.c','-o','jc.o')
        (work/'libjc.a').unlink(missing_ok=True)
        call('ar','rcs','libjc.a','jc.o')
    else:
        call(laser,'build',*flags,'--release','-o','jc.wasm')
e['rungs'][1]=lean
if mode=='bench':
    call('rustc','--edition=2021','-O','--cfg','bench',oracle/'clock.rs','-L',work,'-lstatic=jc','-o','bench')
    print(call('./bench'),end='')
    sys.exit()
if mode!='k':
    call('rustc','--edition=2021','-O',oracle/'clock.rs','-o','clock')
    assert call('./clock')==(oracle/'clock.txt').read_text()
    call('rustc','--edition=2021','-Awarnings','-O',oracle/'process.rs','-o','process')
    assert call('./process')==(oracle/'process.txt').read_text()
    assert harvest(work,call)==(oracle/'messages.txt').read_text()
v=tests()+'\n'+render()+'\n'+'\n'.join((oracle/(name+'.lsrk')).read_text() for name in names[1:])
passed=replay(src+'\n'+v)
print(lean,passed,'Laser tests passed',flush=True)
if mode=='k': sys.exit()
mutations=[('return 10','return 17'),('return 12','return 9'),('limit[1]=0','limit[1]=1'),('sub>=ns','sub<=ns'),('left>5000000','left>5000001')]
for i,(before,after) in enumerate(mutations):
    assert before in src
    (work/'mutant.lsrk').write_text(src.replace(before,after,1)+'\n'+v)
    commands.append('laser test mutant.lsrk --json')
    p=subprocess.run([laser,'test','mutant.lsrk','--json'],cwd=work,text=True,stdout=subprocess.PIPE)
    j=json.loads(p.stdout)
    assert p.returncode==1 and j['failed']>0 and not j['entry_errors'],(before,j)
e['rungs'][2]=dict(process_traces=len((oracle/'process.txt').read_text().splitlines()),clock_vectors=len((oracle/'clock.txt').read_text().splitlines()),passed=passed,
                   builds=['optimized','asan+ubsan','Pilot'],mutations=mutations)
(root/'evidence.json').write_text(json.dumps(e,indent=2)+'\n')
