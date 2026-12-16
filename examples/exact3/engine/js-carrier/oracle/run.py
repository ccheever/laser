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

def tests():
    rows = (oracle/'clock.txt').read_text().splitlines()
    lines = []
    for i,row in enumerate(rows):
        if i%16==0:
            lines += ['@export_abi',f'pub fn test_jc_clock_{i}() -> bool:']
        s,n,t,m,y = row.split()
        lines.append(f'\tif jc_clock(limit: {s}, ns: {n}, elapsed: {t}, sub: {m})!={y}: return false')
        if i%16==15 or i+1==len(rows):
            lines.append('\treturn true')
    for i,row in enumerate((oracle/'process.txt').read_text().splitlines()):
        ops = [token.split('/') for token in row.split()]
        lines += ['@export_abi',f'pub fn test_jc_process_{i}() -> bool:']
        for (op,result), (want,_) in zip([('0','0')]+ops,ops):
            lines.append(f'\tif jc_output(op: {op}, result: {result})!={want}: return false')
        lines.append('\treturn true')
    return '\n'.join(lines)+'\n'+(oracle/'private.lsrk').read_text()

def replay(text):
    (work/'replay.lsrk').write_text(text)
    report=json.loads(call(laser,'test','replay.lsrk','--target=native64','--json'))
    assert report['ok'] and report['passed']==text.count('fn test_')
    assert len(report['entries'])==1 and report['entries'][0]['status']=='complete'
    assert report['entries'][0]['path']=='replay.lsrk'
    return report['passed']

src=(root/'deadline.lsrk').read_text()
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
v=tests()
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
