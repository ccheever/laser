"""Common three-arm and integration runner for the three js crates."""
from pathlib import Path
import time, tempfile, json, hashlib, os, platform, re, shlex, shutil, subprocess, sys

root = Path.cwd()
name = root.name
short = {'api':'ja','intl-collator':'jc','intl-pack':'jp'}[name]
pkg = 'exact-js-'+name
if sys.argv[1:] not in ([],['bench'],['build']):
    sys.exit('usage: ./check.sh [build|bench]')
build_only = sys.argv[1:] == ['build']
rust = None if build_only else Path(os.environ['RUST_TREE']).resolve()
target = Path(os.environ.get("CARGO_TARGET_DIR") or tempfile.mkdtemp(prefix="exact-js-")).resolve()
work = target / ('k-'+name)
work.mkdir(exist_ok=True, parents=True)
os.environ['TMPDIR'] = str(work)
laser = shutil.which(os.environ['LASER'])
if not laser: sys.exit('LASER must name an executable')
def pin(name, variable, checkout):
    value = os.environ.get(variable)
    if not value and variable=="LASER_PIN": value=os.environ.get("K_PIN")
    if not value and "KPORT" in os.environ:
        value=(Path(os.environ["KPORT"])/name).read_text().strip()
    if not value:
        value = subprocess.check_output(["git","-C",checkout,"rev-parse","HEAD"],text=True).strip()
    assert re.fullmatch("[0-9a-f]{40}",value),value
    return value

e = dict(host=platform.platform(), rust_pin=None if build_only else pin("exact3-pin","EXACT3_PIN",rust),
         compiler_pin=pin("compiler-pin","LASER_PIN",Path(laser).resolve().parent),entry='./check.sh')
# Cargo reuses the dependency graph between examples and integration tests.
# Each crate has a private target. No artifacts cross lanes or checks of siblings.
os.environ["CARGO_TARGET_DIR"] = str(work/"cargo")
os.environ["CARGO_PROFILE_RELEASE_LTO"] = "false"
started = time.monotonic()
def progress(label):
    print(name, int(time.monotonic()-started), "s", label, flush=True)
exec(Path(__file__).with_name("batch.py").read_text())
def sha(b):
    return hashlib.sha256(b).hexdigest()
e['compiler_sha256'] = sha(Path(laser).read_bytes())
phase = 'setup'
def run(*args, mutant=False, cwd=root, capture_error=False, **kw):
    cmd = shlex.join(map(str,args)).replace(str(work),'$WORK').replace(str(Path(__file__).parent),'$RUNNER').replace(str(root),'$CRATE').replace(laser,'$LASER').replace(str(target),'$CARGO_TARGET_DIR')
    if "env" in kw:
        switches=("ENTRY_CASE","SKIP_ENTRY","ALTER_RESULT","STOCK_ENTRY")
        cmd="".join(f"{key}={kw['env'][key]} " for key in switches if kw['env'].get(key))+cmd
    e.setdefault(phase,[]).append(cmd)
    p = subprocess.run(args,cwd=cwd,text=True,capture_output=True,**kw)
    if bool(p.returncode) != mutant:
        print(p.stdout,p.stderr,flush=True)
        raise RuntimeError(cmd)
    return p.stderr if capture_error else p.stdout

def test_report(path, mutant=False):
    # Every invocation names one file. An invalidated or unrun test is
    # neither a pass nor evidence that a mutation was detected.
    result=json.loads(run(laser,'test',path,'--json',mutant=mutant))
    assert result['test_report_version']==2 and not result['entry_errors'],path
    entry,=result['entries']
    assert Path(entry['path']).resolve()==path.resolve(),entry['path']
    assert entry['status']=='complete' and entry['tests'],entry
    statuses=[case['status'] for case in entry['tests']]
    assert statuses.count('passed')==result['passed']
    assert statuses.count('failed')==result['failed']
    assert len(statuses)==result['passed']+result['failed']
    assert result['ok']==(not mutant) and bool(result['failed'])==mutant
    return result

if not build_only and sys.argv[1:]!=['bench']:
    e['mutation_sweeps']=json.loads(run('python3',Path(__file__).with_name('manifest.py')))

# Require the published base snapshot even for an archive without Git metadata.
base = root.parents[1]/"base"
e["base_snapshot"]=max(p.name for p in (base/"snapshot").iterdir() if p.name.isdigit())
for directory in sorted(Path("vendor").rglob("base")):
    if directory.is_dir():
        print(run("python3","../../base/refresh.py",directory).replace(str(root), "."),end="",flush=True)
        for f in directory.rglob("*.lsrk"):
            assert f.read_bytes()==(base/"snapshot"/e["base_snapshot"]/f.relative_to(directory)).read_bytes(),f

if os.environ.get("K_PIN") and e["compiler_pin"]!=os.environ["K_PIN"]:
    sys.exit("LASER_PIN does not match K_PIN")
e['rustc'] = run("rustc","--version").strip()
assert e['rustc'].startswith("rustc 1.100.1 "), e['rustc']
major = run('clang','-dumpversion').split('.')[0]
if not shutil.which('wasm-ld-'+major):
    host = re.search('host: (.*)',run('rustc','-vV'))[1]
    linker = Path(run('rustc','--print','sysroot').strip())/'lib/rustlib'/host/'bin/rust-lld'
    for leaf in ('wasm-ld-'+major, 'wasm-ld'):
        link=work/leaf
        link.unlink(missing_ok=True)
        link.symlink_to(linker)
    os.environ['PATH'] = str(work)+os.pathsep+os.environ['PATH']

def stage(path):
    # Stage only writable packages. Siblings, including large unrelated workspaces,
    # are read through links. Never modify a source reached through a link.
    package = 'intl-pack' if short=='jc' and path.name=='ref' else name
    if path.exists() and not (path/'Cargo.toml').is_symlink():
        # A previous version copied a whole tree. Keep it out of the new workspace.
        path.rename(Path(tempfile.mkdtemp(dir=work))/path.name)
    for part, own in [(Path(), 'js'), (Path('js'), package)]:
        here = path/part
        here.mkdir(exist_ok=True,parents=True)
        for src in (rust/part).iterdir():
            if src.name in (own, '.git', 'target'): continue
            dst = here/src.name
            if dst.is_symlink() and dst.resolve()!=src.resolve(): dst.unlink()
            if not dst.is_symlink(): dst.symlink_to(src, target_is_directory=src.is_dir())
    folder = path/'js'/package
    assert not folder.is_symlink()
    shutil.copytree(rust/'js'/package,folder,dirs_exist_ok=True,ignore=shutil.ignore_patterns('target'))
    return folder

ref = None if build_only else stage(work/'ref')
if not build_only:
    flags = ['--offline','--locked','--release','-p','exact-js-'+ref.name]
    examples = ref/'examples'
    examples.mkdir(exist_ok=True)
    os.environ["K_BLOB"]=str(ref/"all.blob")
def link_library(folder,lib):
    (folder/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("K_LIB"));println!("cargo:rustc-link-lib=static='+lib+'");println!("cargo:rerun-if-changed={}/lib'+lib+'.a",env!("K_LIB"));}')
def owner_build():
    src=work/'bridge.lsrk'
    # Native owner graphs can import a declaration-only sibling. Inline
    # executable modules as before and use the exact same public record.
    config=Path("shared/engine_config.lsrk")
    shutil.copyfile(config,work/config.name)
    definition=config.read_text()
    assert host_code.count(definition)==1
    src.write_text('from "engine_config.lsrk" import EngineConfig\n'+
                   host_code.replace(definition,'')+'\n'+Path('owner.lsrk').read_text())
    e['engine_config_sha256']=sha(config.read_bytes())
    e['bridge_sha256']=sha(src.read_bytes())
    run(laser,'build',src,'--lean','--release','--owner','JaSession','--emit-abi',work,
        '--static-lib',work/'libbridge.a')
    os.environ['K_ABI']=str(work/'bridge.rs')

def example(kind):
    dest = examples/(short+'_'+kind+'.rs')
    shutil.copyfile('oracle/'+kind+'.rs',dest)
    if short=="ja" and kind in ("vectors","entry"):
        case=(ref/"tests/seeded.rs").read_text()
        (examples/"stub.inc").write_text("use exact_plan::Value;\n"+case[case.index("struct StubEngine"):case.index("#[test]")])
    if short=='jc' and kind!='vectors':
        text=(ref.parent/'intl-collator/src/lib.rs').read_text()
        decls=text[text.index('#[derive'):text.index('impl Default')]
        (examples/'collator.inc').write_text(decls+Path(__file__).with_name('fragments.rs').read_text()+Path('oracle/adapter/catalogue.rs').read_text())
        seeded=(ref/'tests/seeded.rs').read_text()
        (examples/'regions.inc').write_text(seeded.split('let regions = ')[1].split(';')[0])
    if short=='jp' and kind!='vectors':
        (examples/'pack.inc').write_text(Path(__file__).with_name('fragments.rs').read_text()+Path('oracle/adapter/pack.rs').read_text())
    if kind=='generated' and short!='ja':
        shutil.copyfile('../intl-pack/oracle/locale_cases.rs',examples/'locale_cases.inc')
    progress(kind)
    run('cargo','build',*flags,'--example',dest.stem,cwd=ref)
    binary = work/'cargo/release/examples'/dest.stem
    if kind not in ('entry','vectors'):
        return run(binary,cwd=ref)
    # Only cache pure stock Rust. Cargo has resolved the actual source tree,
    # toolchain and dependencies. Include external inputs read by the binary.
    key = hashlib.sha256(binary.read_bytes())
    for item in (e['rust_pin'], e['rustc'], kind):
        key.update(item.encode())
    if short=='jc': key.update((ref/'all.blob').read_bytes())
    count = (6 if short=='ja' else 13) if kind=='entry' else 1
    key.update(str(count).encode())
    cache = work/('stock-'+key.hexdigest())
    hit = cache.exists()
    if not hit:
        traces = [run(binary,cwd=ref,env=dict(os.environ, ENTRY_CASE=str(i))) for i in range(count)]
        cache.write_text(json.dumps(traces))
    e.setdefault('stock_outputs',{})[kind]=dict(key=key.hexdigest(),sha256=sha(cache.read_bytes()),cached=hit)
    traces=json.loads(cache.read_text())
    assert len(traces)==count and all(t.strip() for t in traces) and len(set(traces))==count
    return traces[0] if kind=='vectors' else traces

phase = 'rung1'
def build_counts(src, *options):
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_][A-Za-z_0-9]*)',src.read_text(),re.M)
    assert len(set(names))==len(names), 'duplicate name in joined K'
    report=json.loads(run(laser,'build',src,'--lean','--release',*options,'--json'))
    assert report['verification_mode']=='lean4'
    if '--owner' in options:
        assert report['owner']==options[options.index('--owner')+1]
        lean=report['lean_ir']
        return dict(approved=lean['approved'],residual=lean['total']-lean['approved'])
    assert report['ok']
    n=report['lean_approved']
    return dict(approved=n,residual=report['lean_total']-n)

def build_wasm(src, dest):
    return build_counts(src,'--target=wasm32','--wasm-ld-arg','-z',
                        '--wasm-ld-arg','stack-size=1048576','-o',dest)

code='\n'.join(Path(f).read_text() for f in Path('oracle/modules').read_text().split())
code=re.sub(r'^from .*\n','',code,flags=re.M)
src=work/(short+'.lsrk')
production=code
if short=='jp':
    production+='\n'+Path('baked.lsrk').read_text()+Path('entry.lsrk').read_text()
src.write_text(production)
e['source_sha256']=sha(production.encode())
progress("building with Lean")
native_flags=['--target=native64']
if short=='jc':
    native_code=production+'\n'+Path('catalogue.lsrk').read_text()
    src.write_text(native_code)
    e['catalogue_sha256']=sha(src.read_bytes())
    native_flags=['--owner','JcCatalogue']
e['native64']=build_counts(src,*native_flags,'--emit-abi',work,
                           '--static-lib',work/('lib'+short+'.a'))
if short=='jc':
    src=work/'portable.lsrk'
    src.write_text(production)
progress(e['native64'])
os.environ['K_LIB']=str(work)
os.environ['K_ABI']=str(work/(short+'.rs'))
host_code=code
if short=='ja':
    host_code+='\n'+'\n'.join(Path(f).read_text() for f in Path("oracle/host_modules").read_text().split())
if sys.argv[1:]!=['bench']:
    e['wasm32']=build_wasm(src,work/(short+'.wasm'))
    progress(e['wasm32'])
if short=='jp' and sys.argv[1:]!=['bench']:
    visitor=Path('provider.lsrk')
    e['provider_visitor']=build_counts(visitor,'--owner','JpProvider',
                                       '--emit-abi',work,'--static-lib',work/'libprovider.a')
    e['provider_sha256']=sha(visitor.read_bytes())
    layout={'__name__':'layout'}
    exec(Path("oracle/layout.py").read_text(),layout)
    manual=work/'export.lsrk'
    manual.write_text(layout['source']())
    e['provider_layout']=build_counts(manual,'--target=native64','--emit-abi',work,
                                     '--static-lib',work/'libexport.a')
    e['layout_sha256']=sha(manual.read_bytes())
if build_only:
    if short=='ja': owner_build()
    print(name,'K-only build',e['native64'],e['wasm32'],flush=True)
    sys.exit()
if short=='ja' and sys.argv[1:]!=['bench']: owner_build()
link_library(ref,'bridge' if short=='ja' and sys.argv[1:]!=['bench'] else short)
if sys.argv[1:]==['bench']:
    print(example('bench'))
    # wait4 reports bytes on Darwin and KiB on Linux. Only charge this child.
    child=subprocess.Popen([work/'cargo/release/examples'/(short+'_bench')],
                           cwd=ref,stdout=subprocess.DEVNULL)
    _,status,usage=os.wait4(child.pid,0)
    child.returncode=os.waitstatus_to_exitcode(status)
    if child.returncode: sys.exit(child.returncode)
    rss=usage.ru_maxrss//1024 if sys.platform=="darwin" else usage.ru_maxrss
    print('peak RSS KiB',rss)
    sys.exit()
def compare_fixture(path,actual):
    expected=Path(path).read_text()
    if actual!=expected:
        (work/Path(path).name).write_text(actual)
        raise RuntimeError(f"Rust oracle changed, compare {path} with {work/Path(path).name}")
phase='rung2'
if Path('oracle/native.rs').exists():
    native=example('native')
    compare_fixture('oracle/native.txt',native)
    e['native_sha256']=sha(native.encode())
    e['native_differential']=len(native.splitlines())
vectors=example('vectors')
if Path("oracle/helpers.lsrk").exists(): vectors=Path("oracle/helpers.lsrk").read_text()+vectors
if short=="jc": vectors=run("python3","oracle/compact.py",ref/"all.blob")+vectors
compare_fixture('oracle/vectors.txt',vectors)
generated=example("generated")
e["generated"]={}
for row in generated.splitlines():
    api, count, valid=row.split()
    assert int(count)>=1_000_000 and 0<int(valid)<=int(count),row
    e["generated"][api]=dict(compared=int(count),accepted=int(valid))
required={"ja":{"access","global_access","decode_arg_list"},"jp":{"locale","pack_base","pack_collator"},
          "jc":{"from_postcard","compare"}}
assert set(e["generated"])==required[short]
print(name,e["generated"],flush=True)
os.environ["ENTRY_CASE"]="0"
reference_traces=example('entry')
if short=="jp":
    # Re-export provider records in scratch. Neither build consumes this copy.
    run("python3","oracle/freeze.py",ref)
    e["provider_streams"]={}
    for line in Path('oracle/provider.sha256').read_text().splitlines():
        expected, leaf=line.split()
        actual=sha((ref/leaf).read_bytes())
        assert actual==expected,leaf
        e["provider_streams"][leaf]=actual
    assert set(e["provider_streams"])=={"base.records","collation.records"}
    run("rustc","--edition=2021","oracle/layout.rs","-L",work,"-l","static=export","-o",work/"export",
        env=dict(os.environ,K_ABI=str(work/"export.rs")))
    run(work/"export",cwd=ref)
    run("python3",root/"oracle/data.py",ref,cwd=work)
    e["provider_export"]={}
    for leaf in ["tables.lsrk","baked.lsrk"]:
        actual=(work/leaf).read_bytes()
        assert actual==Path(leaf).read_bytes(),leaf
        e["provider_export"][leaf]=sha(actual)
def positive(program, path):
    path.write_text(program)
    stats=test_report(path)
    assert stats['ok'] and stats['passed']==program.count('pub fn test_')
    assert set(stats['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    return stats

def negative(program, prefix=''):
    rows=Path('oracle/'+prefix+'mutations.tsv').read_text().splitlines()
    tests=Path('oracle/'+prefix+'witnesses.txt').read_text().splitlines()
    assert len(rows)==len(tests) and rows
    text, labels = clones(program,rows,tests)
    path=work/(short+'_'+prefix+'mutations.lsrk')
    path.write_text(text)
    result=test_report(path,True)
    assert set(result['arms'])==set(e['arms'])
    assert {f['test'] for f in result['failures']}==set(labels)
    assert result['failed']==len(labels) and result['passed']==program.count('pub fn test_')
    e['rejected'].extend(rows)
    e['witnesses'].extend(tests)
    progress(f"{len(rows)} mutations refused")

if short=='jp':
    provider={'__name__':'provider'}
    exec(Path("oracle/provider.py").read_text(),provider)
    fixture=provider['source']()
    stats=positive(fixture,work/'provider_tests.lsrk')
    e['provider_visitor'].update(tests=stats['passed'],arms=stats['arms'])
    broken=work/'provider_fault.lsrk'
    broken.write_text(fixture.replace('if kind==8:', 'if kind==9:'))
    fault=test_report(broken,True)
    assert [f['test'] for f in fault['failures']]==['test_jp_provider']
    e['provider_visitor']['refused']='kind==8 to kind==9'

boundary=Path('oracle/boundaries.lsrk').read_text()
assert Path('oracle/helpers.lsrk').read_text() in vectors
extra=boundary
if short=="ja":
    extra+="\n"+Path("oracle/mode_cases.lsrk").read_text()
    # Test the public files as independent siblings just as a vendor would.
    client=Path("oracle/config_client.lsrk").read_text()
    shutil.copyfile('shared/engine_defaults.lsrk',work/'engine_defaults.lsrk')
    result=positive(client,work/'config_client.lsrk')
    e['config_client']=dict(tests=result['passed'],arms=result['arms'],sha256=sha(client.encode()))
    session=code+'\n'+Path('owner.lsrk').read_text()+'\n'+Path('oracle/config_session.lsrk').read_text()
    result=positive(session,work/'config_session.lsrk')
    e['config_session']=dict(tests=result['passed'],arms=result['arms'],sha256=sha(session.encode()))
if short=='jc':
    window, extra=boundary.split('\n',1)
    assert vectors.startswith(window+'\n')
    fixture=native_code+'\n'+window+'\n'+Path('oracle/catalogue_cases.lsrk').read_text()
    result=positive(fixture,work/'catalogue_tests.lsrk')
    e['catalogue_cases']=dict(tests=result['passed'],arms=result['arms'])
    broken=work/'catalogue_fault.lsrk'
    broken.write_text(fixture.replace('if numeric: option+=4','if numeric: option+=0'))
    fault=test_report(broken,True)
    assert 'test_jc_catalogue' in [f['test'] for f in fault['failures']]
    e['catalogue_cases']['refused']='numeric option bit'
tests=code+'\n'+vectors
path=work/(short+'_tests.lsrk')
stats=positive(tests+'\n'+extra,path)
count=vectors.count('pub fn test_')
e.update(tests=count,arms=stats['arms'],vectors_sha256=sha(vectors.encode()),
         assertions=vectors.count('return false'),rejected=[],witnesses=[],
         extra_cases=stats['passed']-count,boundary_sha256=sha(boundary.encode()))
progress(f"{count} tests and {e['extra_cases']} ABI cases")
wasm=path.with_suffix('.wasm')
build_wasm(path,wasm)
n=int(run('node',Path(__file__).with_name('wasm.js'),wasm).split()[-1])
assert n==stats['passed']
e['wasm32']['passed']=n
if short!='ja':
    full=int(run('node','oracle/full.js',work/(short+'.wasm'),ref))
    e['wasm32']['full_assets' if short=='jp' else 'comparisons']=full
    if short=='jc': assert full==e['native_differential']
negative(tests)
if short=='ja':
    host=work/'ja_plan.lsrk'
    host.write_text(host_code)
    e['native_plan']=build_counts(host,'--target=native64')
    plan=host_code+'\n'+vectors.replace('ja_decode(', 'ja_plan_decode(')+'\n'+Path('oracle/plan_cases.lsrk').read_text()
    result=positive(plan,work/'ja_plan_tests.lsrk')
    e['native_plan'].update(tests=result['passed'],arms=result['arms'])
    negative(plan,'host_')
else:
    exec(Path(__file__).with_name('assets.py').read_text())
exec(Path(__file__).with_name('integration.py').read_text())
progress('complete')
evidence=work/"evidence.json"
evidence.write_text(json.dumps(e,indent=2)+'\n')
print("Evidence",evidence,flush=True)
