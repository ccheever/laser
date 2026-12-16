"""Common three-arm and integration runner for the three js crates."""
from pathlib import Path
import tempfile, json, hashlib, os, platform, re, shlex, shutil, subprocess, sys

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
# Never reuse a Cargo artifact produced against another workspace's sources.
os.environ["CARGO_TARGET_DIR"] = str(work/"cargo-ref")
def sha(b):
    return hashlib.sha256(b).hexdigest()
e['compiler_sha256'] = sha(Path(laser).read_bytes())
phase = 'setup'
def run(*args, mutant=False, cwd=root, **kw):
    cmd = shlex.join(map(str,args)).replace(str(work),'$WORK').replace(str(Path(__file__).parent),'$RUNNER').replace(str(root),'$CRATE').replace(laser,'$LASER').replace(str(target),'$CARGO_TARGET_DIR')
    e.setdefault(phase,[]).append(cmd)
    p = subprocess.run(args,cwd=cwd,text=True,capture_output=True,**kw)
    if bool(p.returncode) != mutant:
        print(p.stdout,p.stderr,flush=True)
        raise RuntimeError(cmd)
    return p.stdout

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
    # A separate Cargo workspace keeps the reference and the test modules untouched.
    shutil.copytree(rust,path,dirs_exist_ok=True,ignore=shutil.ignore_patterns('.git','target'))
    return path/'js'/name

flags = ['--offline','--locked','--release','-p',pkg]
ref = None if build_only else stage(work/'ref')
if short=='jc' and not build_only:
    ref=ref.parent/'intl-pack'
    flags[-1]='exact-js-intl-pack'
if not build_only:
    examples = ref/'examples'
    examples.mkdir(exist_ok=True)
    os.environ["K_BLOB"]=str(ref/"all.blob")
def link_library(folder,lib):
    (folder/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("K_LIB"));println!("cargo:rustc-link-lib=static='+lib+'");println!("cargo:rerun-if-changed={}/lib'+lib+'.a",env!("K_LIB"));}')
def owner_build():
    src=work/'bridge.lsrk'
    src.write_text(host_code+'\n'+Path('owner.lsrk').read_text())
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
        (examples/'collator.inc').write_text(decls+Path('oracle/adapter/catalogue.rs').read_text())
        seeded=(ref/'tests/seeded.rs').read_text()
        (examples/'regions.inc').write_text(seeded.split('let regions = ')[1].split(';')[0])
    if short=='jp' and kind!='vectors':
        shutil.copyfile('oracle/adapter/pack.rs',examples/'pack.inc')
    if kind=='generated' and short!='ja':
        shutil.copyfile('../intl-pack/oracle/locale_cases.rs',examples/'locale_cases.inc')
    if kind in ('bench','native','generated'):
        link_library(ref,'bridge' if short=='ja' and kind=='generated' else short)
    else:
        (ref/'build.rs').unlink(missing_ok=True)
    return run('cargo','run',*flags,'--example',dest.stem,cwd=ref)

phase = 'rung1'
def proof(src, arch):
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_][A-Za-z_0-9]*)',src.read_text(),re.M)
    assert len(set(names))==len(names), 'duplicate name in joined K'
    r = json.loads(run(laser,'verify',src,'--lean','--target='+arch,'--json'))
    assert r['ok'] and r['lean_certify_ok']
    n=r['lean_approved_sites']
    return dict(approved=n,residual=r['lean_total_sites']-n)

code='\n'.join(Path(f).read_text() for f in Path('oracle/modules').read_text().split())
code=re.sub(r'^from .*\n','',code,flags=re.M)
src=work/(short+'.lsrk')
production=code
if short=='jp':
    production+='\n'+Path('baked.lsrk').read_text()+Path('entry.lsrk').read_text()
src.write_text(production)
e['source_sha256']=sha(production.encode())
e['native64']=proof(src,'native64')
run(laser,'build',src,'--lean','--release','--target=native64','--emit-abi',work,
    '--static-lib',work/('lib'+short+'.a'))
os.environ['K_LIB']=str(work)
os.environ['K_ABI']=str(work/(short+'.rs'))
host_code=code
if short=='ja':
    host_code+='\n'+'\n'.join(Path(f).read_text() for f in Path("oracle/host_modules").read_text().split())
if build_only:
    e['wasm32']=proof(src,'wasm32')
    run(laser,'build',src,'--lean','--release','--target=wasm32','--wasm-ld-arg','-z',
        '--wasm-ld-arg','stack-size=1048576','-o',work/(short+'.wasm'))
    if short=='ja': owner_build()
    print(name,'K-only build',e['native64'],e['wasm32'],flush=True)
    sys.exit()
if sys.argv[1:]==['bench']:
    print(example('bench'))
    # wait4 reports bytes on Darwin and KiB on Linux. Only charge this child.
    child=subprocess.Popen([work/'cargo-ref/release/examples'/(short+'_bench')],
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
if short=="ja": owner_build()
generated=example("generated")
e["generated"]={}
for row in generated.splitlines():
    api, count, valid=row.split()
    assert int(count)>=1_000_000 and 0<int(valid)<=int(count),row
    e["generated"][api]=dict(compared=int(count),accepted=int(valid))
required={"ja":{"global_access","decode_arg_list"},"jp":{"locale","pack_base","pack_collator"},
          "jc":{"from_postcard","compare"}}
assert set(e["generated"])==required[short]
print(name,e["generated"],flush=True)
os.environ["ENTRY_CASE"]="0"
reference_traces=[example('entry')]
trace_count=6 if short=="ja" else 13
for index in range(1,trace_count):
    variant=str(index)
    reference_traces.append(run(work/"cargo-ref/release/examples"/(short+"_entry"),cwd=ref,
                                env=dict(os.environ,ENTRY_CASE=variant)))
assert all(t.strip() for t in reference_traces)
assert len(set(reference_traces))==len(reference_traces)
if short=="jp":
    # Re-export provider records in scratch. Neither build consumes this copy.
    run("python3","oracle/freeze.py",ref)
    run("python3",root/"oracle/data.py",ref,cwd=work)
    e["provider_export"]={}
    for leaf in ["tables.lsrk","baked.lsrk"]:
        actual=(work/leaf).read_bytes()
        assert actual==Path(leaf).read_bytes(),leaf
        e["provider_export"][leaf]=sha(actual)
def test(code,mutant=False):
    path=work/(short+('_bad' if mutant else '_tests')+'.lsrk')
    path.write_text(code+'\n'+vectors)
    return test_report(path,mutant)
stats=test(code)
assert stats['ok'] and stats['passed']==vectors.count('pub fn test_')
assert set(stats['arms'])=={'native-o3','native-asan-ubsan','pilot'}
e.update(tests=stats['passed'],arms=stats['arms'],vectors_sha256=sha(vectors.encode()),
         assertions=vectors.count('return false'),rejected=[])
print(name,e['native64'],stats['passed'],'tests',flush=True)
path=work/(short+'_tests.lsrk')
wasm=work/(short+'.wasm')
e['wasm32']=proof(src,'wasm32')
run(laser,'build',path,'--lean','--release','--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',wasm)
n=int(run('node',Path(__file__).with_name('wasm.js'),wasm).split()[-1])
assert n==e['tests']
e['wasm32']['passed']=n
if short=="jp":
    run(laser,"build",src,"--lean","--release","--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o",wasm)
    e["wasm32"]["full_assets"]=int(run("node","oracle/full.js",wasm,ref))
if short=="jc":
    e["wasm32"]["comparisons"]=int(run("node","oracle/full.js",wasm,ref))
    assert e["wasm32"]["comparisons"]==e["native_differential"]
for row in Path('oracle/mutations.tsv').read_text().splitlines():
    old,new=row.split('\t')
    new=new.replace(r"\n","\n").replace(r"\t","\t")
    assert old in code,old
    r=test(code.replace(old,new,1),True)
    assert r['failed'],row
    e['rejected'].append(row)
    print('refused',old,flush=True)
assert e['rejected']
if short=='ja':
    host=work/'ja_plan.lsrk'
    host.write_text(host_code)
    e['native_plan']=proof(host,'native64')
    vectors=vectors.replace('ja_decode(', 'ja_plan_decode(')
    columns=Path("oracle/plan_cases.lsrk").read_text()
    vectors+="\n"+columns
    result=test(host_code)
    assert result['ok'] and result['passed']==e['tests']+columns.count('pub fn test_') and result['arms']==stats['arms']
    e['native_plan'].update(tests=result['passed'],arms=result['arms'])
    for row in Path('oracle/host_mutations.tsv').read_text().splitlines():
        old,new=row.split('\t')
        assert old in host_code
        assert test(host_code.replace(old,new,1),True)['failed'],row
        e['rejected'].append(row)
        print('refused',old,flush=True)
if Path('oracle/adapter/install.py').exists(): exec(Path(__file__).with_name('integration.py').read_text())
if short!="ja":
    phase="asset_checks"
    run("python3",Path(__file__).with_name("assets.py"),work,str(e["wasm32"].get("full_assets",0)))
    e["rung2_assets"]=json.loads((work/"assets.json").read_text())
    for item in e["rung2_assets"]["refused"]: print("asset refused",item["mutation"].split("\t")[0],flush=True)
evidence=work/"evidence.json"
evidence.write_text(json.dumps(e,indent=2)+'\n')
print("Evidence",evidence,flush=True)
