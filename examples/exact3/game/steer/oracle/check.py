"""Build both targets from a fixed module order, then compare with the pinned Rust package."""
import json,os,platform,subprocess,sys,shlex,hashlib,re
from pathlib import Path
from audit import audit
here=Path.cwd()
name='steer'
game=Path(os.environ['RUST_TREE'],'game') if os.environ.get('RUST_TREE') else None
s=Path(os.environ['S'])
import shutil

def joined(path):
    # fields.lsrk is already joined immediately before number.lsrk.
    text=path.read_text()
    if path.name=='number.lsrk':
        header='from "fields.lsrk" import base_Decimal, base_Width'
        assert text.splitlines()[0]==header
        return text.split('\n',1)[1]
    return text

def verify_base():
    snapshots=here.parents[1]/'base/snapshot'
    manifest=json.loads(Path('oracle/base.json').read_text())
    paths=sorted(Path('vendor/base').rglob('*.lsrk'))
    assert set(map(str,paths))==set(manifest)
    for path in paths:
        digest=hashlib.sha256(path.read_bytes()).hexdigest()
        assert digest==manifest[str(path)],path
        if snapshots.is_dir():
            newest=max(x for x in snapshots.iterdir() if x.is_dir() and x.name.isdecimal())
            assert path.parent.name==newest.name and path.read_bytes()==(newest/path.name).read_bytes(),path
        print(path,'matches snapshot',path.parent.name,flush=True)
    return manifest

laser=shutil.which(os.environ['LASER'])
assert laser, 'LASER must identify the compiler executable'
dep=Path(os.environ['CARGO_TARGET_DIR'],'release')
def pin(file,env):
    root=os.environ.get('KPORT')
    if root and (path:=Path(root,file)).is_file():
        return path.read_text().strip()
    return os.environ[env]
e=dict(host=platform.platform(),commands=[],base=verify_base())
def run(*args,cwd=here,negative=False):
    args=list(map(str,args))
    cmd=shlex.join(args)
    print(cmd,flush=True)
    result=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    e['commands'].append(dict(command=cmd,exit=result.returncode))
    if result.returncode and not negative:
        print(result.stdout[-3000:])
        raise SystemExit(result.returncode)
    return result.stdout
def compiler_commit():
    # The compiler can be built outside the port checkout. Query its repository,
    # falling back to the supplied compiler pin for a standalone binary.
    parent=Path(laser).resolve().parent
    for root in (parent,*parent.parents):
        if (root/'.git').exists() and (root/'crates/laser-cli').is_dir():
            return run('git','rev-parse','HEAD',cwd=root).strip()
    return pin('compiler-pin','K_PIN')

def rust(source,link=False):
    cmd=['rustc','--edition=2021','-Copt-level=3','-Coverflow-checks=yes',here/'oracle'/f'{source}.rs','-L',f'dependency={dep}/deps','-o',s/source]
    for folder in dep.glob("build/*/*/out"): cmd.extend(["-L","dependency="+str(folder)])
    for crate in [name,'core','math','data','spatial']:
        lib=dep/f'libexact_game_{crate}.rlib'
        if lib.exists(): cmd.extend(['--extern',f'exact_game_{crate}={lib}'])
    if link: cmd.extend(['-Clink-arg='+str(s/'port.o')])
    run(*cmd,cwd=game)
expand=s/'expand.lsrk'
expand.write_text('\n'.join(joined(Path('vendor/game',n)) for n in ['../base/006/text.lsrk','../base/006/fields.lsrk','../base/006/number.lsrk','data/text.lsrk','math/types.lsrk','math/shader_fns.lsrk','math/shaders/expand.lsrk']))
audit(expand.read_text())
run(laser,'build',expand,'--lean','--release','--target=wasm32','-o',s/'expand.wasm',cwd=s)
run('node','oracle/expand.mjs')
body='\n'.join(joined(s/p if p=='definitions.lsrk' else Path(p)) for p in Path('modules').read_text().split())
e['checked_names']=audit(body)
e['source_sha256']=hashlib.sha256(body.encode()).hexdigest()
def make_suite(vectors):
    suite=Path('oracle/replay.lsrk').read_text()+'\n'
    for i,expr in enumerate(vectors):
        suite+=f'pub fn test_vector_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n'
    suite+='@export_abi\npub fn run_vectors() -> u32:\n\tfacets no_gc, fuel\n'
    for i in range(len(vectors)):suite+=f'\tif not test_vector_{i}(): return {i+1}\n'
    private=re.findall(r'^pub fn (test_\w+)\(\) -> bool:',Path('oracle/replay.lsrk').read_text(),re.M)
    for i,fn in enumerate(private,len(vectors)+1):suite+=f'\tif not {fn}(): return {i}\n'
    suite+='\treturn 0\n'
    return suite
if sys.argv[1:] in (['replay'],['wasm-replay']):
    vectors=Path('oracle/vectors.txt').read_text().splitlines()
    assert vectors
    suite=make_suite(vectors)
    audit(body+'\n'+suite)
    tests=s/'suite.lsrk'
    tests.write_text(body+'\n'+suite)
    if sys.argv[1:]==['wasm-replay']:
        run(laser,'build',tests,'--release','--lean','--target=wasm32','-o',s/'suite.wasm',cwd=s)
        run('node','oracle/wasm.mjs')
        sys.exit()
    r=json.loads(run(laser,'test',tests,'--target=native64','--json',cwd=s))
    assert r['ok'] and r['passed']==len(vectors)+len(re.findall(r'^pub fn test_',Path('oracle/replay.lsrk').read_text(),re.M))
    print(r)
    sys.exit()
if sys.argv[1:]!=['build']:
    e['rust']=run('git','rev-parse','HEAD',cwd=game).strip() if (game.parent/'.git').exists() else pin('exact3-pin','EXACT3_PIN')
    e['laser']=compiler_commit()
    e['compiler_sha256']=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    e['rustc']=run('rustc','--version',cwd=game).strip()
src=s/'port.lsrk'
src.write_text(body)
for target in ['native64','wasm32']:
    report=json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
    assert report['ok'] and report['certify_ok'],report['certification_errors']
    e[target]={k:report[k] for k in ('lean_approved_sites','lean_total_sites')}
    e[target]['residual']=report['lean_total_sites']-report['lean_approved_sites']
run(laser,'build',src,'--release','--lean','--target=native64','--emit-abi',s/'abi',cwd=s)
run('clang','-O3','-std=c11','-ffp-contract=off','-c',s/'abi/port.c','-o',s/'port.o')
if sys.argv[1:]==['build']:
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',s/'port.wasm',cwd=s)
    sys.exit()
run('cargo','build','--offline','--locked','--release','-p','exact-game-'+name,'-p','exact-game-core','-p','exact-game-math','-p','exact-game-data','-p','exact-game-spatial',cwd=game)
if sys.argv[1:]==['bench']:
    rust('bench',True)
    # wait4 reports the measured child only. Darwin uses bytes, Linux KiB.
    with (s/'sample-output').open('w') as stream:
        proc=subprocess.Popen([s/'bench'],stdout=stream)
        _,status,usage=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        if proc.returncode: raise SystemExit(proc.returncode)
    peak=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
    samples=(s/'sample-output').read_text()+f'{peak} maximum resident set size (bytes)\n'
    print(samples)
    (s/'bench.txt').write_text(samples)
    sys.exit()
if Path('oracle/harvest.py').exists(): run('python3','oracle/harvest.py')
rust('vectors')
vectors=run(s/'vectors').splitlines()
assert vectors
vector_path=Path('oracle/vectors.txt')
if sys.argv[1:]==['harvest']:
    (s/'vectors.txt').write_text('\n'.join(vectors)+'\n')
    sys.exit()
assert vector_path.read_text().splitlines()==vectors,'Rust output differs from committed vectors'
e['vectors']=len(vectors)
suite=make_suite(vectors)
tests=s/'suite.lsrk'
tests.write_text(body+'\n'+suite)
def test(code,negative=False):
    tests.write_text(code+'\n'+suite)
    result=run(laser,'test',tests,'--target=native64','--json',negative=negative,cwd=s)
    try: return json.loads(result)
    except ValueError: print(result[:1500]);raise
audit(body+'\n'+suite)
r=test(body)
print(str(r)[:500],flush=True)
assert r['ok'] and r['passed']==len(vectors)+len(re.findall(r'^pub fn test_',Path('oracle/replay.lsrk').read_text(),re.M))
e['three_arm_passed']=r['passed']
run(laser,'build',tests,'--release','--lean','--target=wasm32','-o',s/'suite.wasm',cwd=s)
run('node','oracle/wasm.mjs')
e['wasm_passed']=len(vectors)
e['wasm_total_passed']=r['passed']
e['mutations']=[]
for line in Path('oracle/mutations.tsv').read_text().splitlines():
    before,after=line.split('\t')
    assert before in body
    r=test(body.replace(before,after,1),True)
    assert r.get('failed',0)>0,(line,str(r)[:500])
    e['mutations'].append([before,after,r['failed']])
tests.write_text(body+'\n'+suite)
if Path('oracle/adapter/run.py').exists():
    result=run('python3','oracle/adapter/run.py')
    print(result[-1000:])
    e['integration']=json.loads(result.splitlines()[-1])
assert e['laser']==compiler_commit()
assert e['compiler_sha256']==hashlib.sha256(Path(laser).read_bytes()).hexdigest()
report=json.dumps(e,indent=2)
for value,label in [(s,'$S'),(here,'$PWD'),(dep.parent,'$CARGO_TARGET_DIR'),(laser,'$LASER')]:
    report=report.replace(str(value),label)
(s/'evidence.json').write_text(report+'\n')
