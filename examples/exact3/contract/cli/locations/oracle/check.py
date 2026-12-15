import os, sys, re, subprocess, json, platform, shutil, tempfile
from pathlib import Path

env = os.environ
here = Path.cwd()
mode = sys.argv[1:] or ['check']
laser = env['LASER']
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / 'locations'
work.mkdir(exist_ok=True, parents=True)
if mode == ['replay']:
    work = Path(tempfile.mkdtemp(dir=work))
env['LOC_WORK']=env['TMPDIR']=str(work)
rust = Path(env.get('RUST_TREE', '.')).resolve()
info = dict(host=platform.platform(), compiler_pin=env['K_PIN'], exact3_pin=env['EXACT3_PIN'],
            rustc_version=subprocess.check_output(['rustc','--version'],text=True).strip(),
            rungs={'1':[], '2':[], '3':[]})

def run(args, cwd=work, rung=2, fault=False):
    args = list(map(str,args))
    cmd = ' '.join(args).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(here),'$HERE')
    print(cmd,flush=True)
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,text=True)
    if fault:
        assert p.returncode and json.loads(p.stdout)['failed']>0, p.stdout[:300]
    elif p.returncode:
        print(p.stdout[-1200:])
        p.check_returncode()
    entry = dict(command=cmd,exit=p.returncode)
    info['rungs'][str(rung)].append(entry)
    if 'CheckIr sites' in p.stdout:
        a,n,b = re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',p.stdout).groups()
        entry.update(approved=int(a),total=int(n),residual=int(b))
    if 'test' in args and '--json' in args:
        data=json.loads(p.stdout)
        for key in ['passed','failed','arms','fuel_exhausted']:
            entry[key]=data[key]
        assert not data['fuel_exhausted']
        print(entry)
    return p.stdout

def compile_driver(name, extra=()):
    cmd = ['--edition=2024','-O','-C','panic=abort',str(here/'oracle'/(name+'.rs')),
           '-o',str(work/name),'--extern','contract='+str(libs['contract']),*extra]
    for d in sorted({f.parent for f in files}):
        cmd += ['-L','dependency='+str(d)]
    (work/(name+'.args')).write_text('\n'.join(map(str,cmd))+'\n')
    run(['rustc','@'+str(work/(name+'.args'))],rust)

def literal(s):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(s))+'"'

def replay(row):
    kind,raw,expect = row.split('\t')
    return 'cli_loc_'+kind+'_case('+('plan' if kind=='digest' else 'raw')+': '+literal(raw)+', expected: b"'+expect+'")'

def join():
    parts = [Path('vendor/base/digest.lsrk'),*sorted(here.glob('*.lsrk'))]
    return '\n'.join(re.sub('^(  )+',lambda m:'\t'*(len(m[0])//2),f.read_text(),flags=re.M) for f in parts)+'\n'

def test(source, fault=False):
    (work/'cases.lsrk').write_text(source)
    run([laser,'test','cases.lsrk','--json','--pilot-fuel','200000000'],fault=fault)

vectors=Path('oracle/vectors.tsv')
if mode!=['replay']:
    for f in Path('vendor/base').glob('*.lsrk'):
        snap=sorted(Path('../../../base/snapshot').iterdir())[-1]
        assert (snap/f.name).read_bytes()==f.read_bytes()
        print(f,snap.name)
    output=run(['cargo','build','--release','--offline','--locked','-p','contract','--lib','--message-format=json'],rust)
    artifacts=[json.loads(x) for x in output.splitlines() if x.startswith('{')]
    files=[Path(f) for a in artifacts for f in a.get('filenames',[]) if f.endswith(('.rlib','.dylib','.so'))]
    libs={a['target']['name']:Path(f) for a in artifacts for f in a.get('filenames',[]) if f.endswith('.rlib')}
    compile_driver('harvest')
    actual=run([work/'harvest'],rust)
    (work/'vectors.tsv').write_text(actual)
    if mode==['capture']:
        vectors.write_text(actual)
    assert actual==vectors.read_text(), 'Rust vectors differ'
source=join()
rows=vectors.read_text().splitlines()
cases=source+Path('oracle/replay.lsrk').read_text()+'\n'
for i,row in enumerate(rows):
    cases+=f'pub fn test_cli_loc_{i}() -> bool:\n\treturn {replay(row)}\n'
if mode==['replay']:
    try: test(cases)
    finally: shutil.rmtree(work)
    sys.exit()
(work/'loc.lsrk').write_text(source)
run([laser,'build','loc.lsrk','--release','--lean','--static-lib','libloc.a','--emit-abi','abi'],rung=1)
if mode==['bench']:
    compile_driver('bench',['--extern','sha2='+str(libs['sha2']),'-L',str(work),'-lstatic=loc'])
    report=run([work/'bench'],rust)
    Path('oracle/bench.csv').write_text(report)
    print(report)
    sys.exit()
test(cases)
faults=[('b>>4','b>>5'),('b"contract:"','b"contracT:"')]
for a,b in faults:
    assert source.count(a)==1
    test(cases.replace(a,b,1),True)
info.update(vectors=len(rows),mutations=len(faults))
Path('evidence.json').write_text(json.dumps(info,indent=2)+'\n')
