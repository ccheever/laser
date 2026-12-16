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
            assert path.read_bytes()==(newest/path.name).read_bytes(),path
        print(path,'matches snapshot',newest.name if snapshots.is_dir() else path.parent.name,flush=True)
    game_files=json.loads(Path('oracle/game.json').read_text())
    vendor=Path('vendor/game')
    paths=sorted(p for p in vendor.rglob('*') if p.is_file())
    assert set(map(str,paths))==set(game_files), 'game vendor inventory changed'
    for path in paths:
        data=path.read_bytes()
        assert hashlib.sha256(data).hexdigest()==game_files[str(path)],path
        provider=here.parent/path.relative_to(vendor)
        if provider.is_file() or (here.parents[1]/'PORTING.md').is_file():
            assert provider.read_bytes()==data, f'stale {path} vs {provider}'
    print('Verified',len(paths),'game files against manifest and available providers',flush=True)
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
e['vendor_game_sha256']=hashlib.sha256(Path('oracle/game.json').read_bytes()).hexdigest()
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
def test_report(result):
    report=json.loads(result)
    assert report['test_report_version']==2 and report['entry_errors']==0, str(report)[:700]
    entry,=report['entries']
    assert entry['path']==str(tests) and entry['status']=='complete', str(entry)[:700]
    assert entry['tests'] and all(t['status'] in ('passed','failed') for t in entry['tests'])
    assert report['passed']+report['failed']==len(entry['tests'])
    return report

def compiler_commit():
    return os.environ.get('K_PIN') or pin('compiler-pin','LASER_PIN')

def build_reference():
    # Trust only artifacts reported by this build, even with a reused target.
    args=['cargo','build','--offline','--locked','--release','--message-format=json']
    for package in [name,'core','math','data','spatial']:
        args.extend(['-p','exact-game-'+package])
    artifacts={}
    folders=set()
    for line in run(*args,cwd=game).splitlines():
        if not line.startswith('{'): continue  # Cargo status messages on stderr
        item=json.loads(line)
        if item['reason']!='compiler-artifact': continue
        for f in item['filenames']:
            if f.endswith(('.rlib','.dylib','.so','.rmeta')):
                folders.add(Path(f).parent)
            if f.endswith('.rlib'):
                artifacts[item['target']['name']]=f
    return artifacts,sorted(folders)

def rust(source,link=False):
    os.environ['CARGO_PKG_NAME']='exact-game-'+name
    cmd=['rustc','--edition=2021','-Copt-level=3','-Coverflow-checks=yes',here/'oracle'/f'{source}.rs','-o',s/source]
    for folder in folders: cmd.extend(['-L','dependency='+str(folder)])
    for package in [name,'core','math','data','spatial']:
        crate='exact_game_'+package
        cmd.extend(['--extern',f'{crate}={artifacts[crate]}'])
    if link: cmd.extend(['-Clink-arg='+str(s/'port.o')])
    run(*cmd,cwd=game)

wasm=shutil.which('wasm-ld') is not None
if not wasm:
    e['wasm_skip']='Laser wasm32 link skipped: wasm-ld not on PATH'
    print(e['wasm_skip'],flush=True)
# Mirror game/math/build.sh --tie in the expander and the library.
arch=run('clang','-dumpmachine').strip().split('-')[0]
assert arch in ('arm64','aarch64','x86_64','amd64'),arch
right=arch in ('x86_64','amd64')
e['gm_right_tie']=right
tie='const GM_RIGHT_TIE: bool='+str(right).lower()+'\n'
if wasm and sys.argv[1:] not in (['replay'],['wasm-replay']):
    expand=s/'expand.lsrk'
    expand.write_text(tie+'\n'.join(joined(Path('vendor/game',n)) for n in ['../base/007/text.lsrk','../base/007/fields.lsrk','../base/007/number.lsrk','data/text.lsrk','math/types.lsrk','math/shader_fns.lsrk','math/shaders/expand.lsrk']))
    audit(expand.read_text())
    run(laser,'build',expand,'--lean','--release','--target=wasm32','-o',s/'expand.wasm',cwd=s)
    run('node','oracle/expand.mjs')
    assert (s/'definitions.lsrk').read_bytes()==Path('definitions.lsrk').read_bytes()
body='\n'.join(joined(Path(p)) for p in Path('modules').read_text().split())
body=body.replace('\n','\n'+tie,1)  # keep the rows import first
rows=Path('rows.lsrk').read_bytes()
(s/'rows.lsrk').write_bytes(rows)
e['rows_sha256']=hashlib.sha256(rows).hexdigest()
checked=rows.decode()+'\n'+body
e['checked_names']=audit(checked)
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
    audit(checked+'\n'+suite)
    tests=s/'suite.lsrk'
    tests.write_text(body+'\n'+suite)
    if sys.argv[1:]==['wasm-replay']:
        assert wasm, 'wasm-replay needs wasm-ld'
        run(laser,'build',tests,'--dev','--lean','--target=wasm32','-o',s/'suite.wasm',cwd=s)
        run('node','oracle/wasm.mjs')
        sys.exit()
    r=test_report(run(laser,'test',tests,'--native-timeout-ms','3600000','--target=native64','--json',cwd=s))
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
    if wasm: run(laser,'build',src,'--release','--lean','--target=wasm32','-o',s/'port.wasm',cwd=s)
    sys.exit()
artifacts,folders=build_reference()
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
    result=run(laser,'test',tests,'--native-timeout-ms','3600000','--target=native64','--json',negative=negative,cwd=s)
    try: return test_report(result)
    except ValueError: print(result[:1500]);raise
audit(checked+'\n'+suite)
r=test(body)
print(str(r)[:500],flush=True)
assert r['ok'] and r['passed']==len(vectors)+len(re.findall(r'^pub fn test_',Path('oracle/replay.lsrk').read_text(),re.M))
e['three_arm_passed']=r['passed']
if wasm:
    run(laser,'build',tests,'--release','--lean','--target=wasm32','-o',s/'suite.wasm',cwd=s)
    run('node','oracle/wasm.mjs')
    e['wasm_passed']=len(vectors)
    e['wasm_total_passed']=r['passed']
# Stop at the first mismatch. Only a successfully compiled suite with a
# failing K result counts. Tool, linker and JS errors still abort the check.
def first_failure(code):
    tests.write_text(code+'\n'+suite)
    run(laser,'build',tests,'--dev','--lean','--target=wasm32','-o',s/'fault.wasm',cwd=s)
    status,index=json.loads(run('node','oracle/fault.mjs'))
    if status: return {'trap':status}
    assert 0<=index<=e['three_arm_passed'],index
    if index: return {'case':index}
    return None

if wasm: assert first_failure(body) is None
e['mutations']=[]
e['mutation_witnesses']=[]
for line in Path('oracle/mutations.tsv').read_text().splitlines():
    before,after=line.split('\t')
    assert before in body
    changed=body.replace(before,after,1)
    witness=first_failure(changed) if wasm else None
    if witness:
        failed=1
    else:
        r=test(changed,True)
        assert r.get('failed',0)>0,(line,str(r)[:500])
        failed=r['failed']
        witness={'native_failures':failed}
    e['mutations'].append([before,after,failed])
    e['mutation_witnesses'].append(witness)
tests.write_text(body+'\n'+suite)
if Path('oracle/adapter/run.py').exists():
    result=run('python3','oracle/adapter/run.py')
    print(result[-1000:])
    e['integration']=json.loads(result.splitlines()[-1])
assert e['laser']==compiler_commit()
assert e['compiler_sha256']==hashlib.sha256(Path(laser).read_bytes()).hexdigest()
report=json.dumps(e,indent=2)
for value,label in [(s,'$S'),(game.parent,'$RUST_TREE'),(here,'$PWD'),(dep.parent,'$CARGO_TARGET_DIR'),(laser,'$LASER')]:
    report=report.replace(str(value),label)
(s/'evidence.json').write_text(report+'\n')
