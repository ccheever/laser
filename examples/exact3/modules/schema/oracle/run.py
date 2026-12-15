"""Generate Rust vectors, replay each exact answer in K and link a scratch overlay."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path
from selection import select

root = Path.cwd()
lane = Path(os.environ['LANE_ROOT'])
kport = Path(os.environ['KPORT'])
rust_tree = Path(os.environ.get('RUST_TREE',lane/'rust'))
laser = os.environ['LASER']
scratch = lane / 'scratch'
work = scratch / 'workspace'
d = scratch / 'schema'
d.mkdir(exist_ok=True)
tools = scratch / 'bin'
tools.mkdir(exist_ok=True)
if not work.exists():
    shutil.copytree(rust_tree, work, symlinks=True)
crate = work / 'modules/schema'
src = crate / 'src'
orig = rust_tree / 'modules/schema/src'
examples = crate / 'examples'
examples.mkdir(exist_ok=True)
evidence = root / 'evidence.json'
report = dict(rust_pin=(kport/'exact3-pin').read_text().strip(),
              compiler_pin=(kport/'compiler-pin').read_text().strip(),
              host=platform.platform(), machine=platform.machine(), rustc=subprocess.check_output(['rustc','--version'],text=True).strip())
stage = report['rung2'] = dict(commands=[])
bench = sys.argv[1:] == ['bench']
if not bench:
    evidence.unlink(missing_ok=True)


def run(*args, cwd=d, mutation=False):
    cmd = shlex.join(map(str,args)).replace(laser,'$LASER').replace(str(lane),'$LANE_ROOT')
    stage['commands'].append(cmd)
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if mutation and p.returncode and '"failed"' in p.stdout:
        r=json.loads(p.stdout)
        if r['failed'] > 0 and r['passed']+r['failed']>0:
            return r['failed']
    if p.returncode or mutation:
        raise RuntimeError(cmd+'\n'+p.stderr[-3000:]+p.stdout[:1500])
    return p.stdout


def cargo(verb,*args):
    return run('cargo',verb,'--offline','--locked',*args,cwd=work)


def fixtures():
    code = (orig/'tests.rs').read_text()
    def function(name):
        start = code.index('fn '+name+'(')
        return code[start:code.index('\n}',start)+2]+'\n'
    android=(orig/'android.rs').read_text()
    a=android[android.index("    const BASE:"):android.index("    #[test]")]
    cases=[function(n) for n in re.findall(r'(?m)^fn ((?:closure_isolates|seeded_offline_preflight|seeded_closure)\w*)\(',code)]
    assert len(cases)==3
    a+='\n'.join(cases)+'\nfn harvested_closure_cases(){'+''.join(f.split(' {')[0][3:]+';' for f in cases)+'}\n'
    export=(orig/'export.rs').read_text()
    a+=export[export.index("    fn sample_schema()"):export.index("    #[test]")]+'\n'
    native=code[code.index("fn names_of"):].replace("#[test]","").replace("codegen::generate_", "generate_").replace("println!(", "eprintln!(")
    names=re.findall(r'(?m)^fn (\w+)\(\) \{',native)
    assert len(names)>=10
    a+=native+'\nfn harvested_native(){'+''.join(n+'();' for n in names)+'}\n'
    return a+''.join(function(n) for n in ('all_targets','sample_media_schema','sample_maps_schema','two_slice_schema'))


def literal(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'


def replay(i,v):
    name,src,ok,value = v
    b = value.encode()
    n = len(b) if ok else -3-len(b)
    size=max(1,len(b))
    prep,extra='',''
    if name in ('solve_closure','target_schema_digest','host_support_table_generate','release_check'):
        size+=len(src)*3
    if name.startswith(('generate_kotlin','generate_swift6','generate_rust')): size+=len(src)*2
    if name in ('protocol_routes','apple_access','android_permissions'):
        prep=f'  var work: FixedArray[u8, {max(16, len(src)*5)}]=fixed_new()\n'
        extra='edit work: work.as_mut_slice(), '
        size=max(size, len(src)*2)
    if name=='interface':
        size=max(size+1024,len(src)*3,1024)
        prep=f'  var work: FixedArray[u8, {size}]=fixed_new()\n  var cache: FixedArray[u8, {size}]=fixed_new()\n'
        extra='edit work: work.as_mut_slice(), edit cache: cache.as_mut_slice(), '
    if name.endswith('_from_toml') or name in ('parse_read','source_files','mac_framework_alias','add_sources','implementation','release_for','inspect','release'):
        size=max(size+512,len(src)*(4 if name.endswith("_from_toml") else 6))
        prep=f'  var work: FixedArray[u8, {size}]=fixed_new()\n'
        extra='edit work: work.as_mut_slice(), '
    if name in ('export_declaration_json','declaration','swift_pins'):
        size=max(size,len(src)*(5 if name=="swift_pins" else 2),256)
        prep=f'  var work: FixedArray[u8, {size}]=fixed_new()\n  var tape: FixedArray[u32, {size}]=fixed_new()\n'
        extra='edit work: work.as_mut_slice(), edit tape: tape.as_mut_slice(), '
    return f'''@export_abi
pub fn test_ms_{name}_{i}() -> bool:
  facets no_gc, fuel
  var buf: FixedArray[u8, {size}]=fixed_new()
{prep}  let result=ms_{name}(s: {literal(src)}, {extra}edit dst: buf.as_mut_slice())
  if result!={n}: return false
  return buf.as_slice().eq_at(0, {literal(b)})
'''


def join(paths):
    return "\n".join(re.sub(r"(?m)^from .* import .*", "", Path(p).read_text()).expandtabs(2) for p in paths)


paths=Path('oracle/order').read_text().splitlines()
body=join(paths)
lib=d/'schema.lsrk'
lib.write_text(body)
report['source_sha256']=hashlib.sha256(body.encode()).hexdigest()


def build():
    run(laser,'build',lib,'--target=native64','--release','--lean','--emit-abi',d,
        '--static-lib',d/'libschema.a')


def proof(target):
    r=json.loads(run(laser,'verify',lib,'--lean','--target='+target,'--json'))
    assert r['ok'] and r['lean_certify_ok']
    a=r['lean_approved_sites']
    return dict(approved=a,residual=r['lean_total_sites']-a)


if not bench:
    (examples/'fixtures.inc').write_text(fixtures())
    local=(orig/'local.rs').read_text()
    libsrc=(orig/'lib.rs').read_text()
    (examples/'private.inc').write_text(local[local.index('struct Interface {'):local.index('/// Map a local export')]+libsrc[libsrc.index('fn is_slug('):])
    fs=local[local.index("fn child("):local.index("struct Workspace {")]
    for fn in ["child","source_files","add_sources"]:
        fs=fs.replace("fn "+fn+"(","pub(super) fn "+fn+"(")
    (examples/'filesystem.inc').write_text(fs)
    shutil.copyfile("oracle/adapter/fs.rs",examples/"host.inc")
    harvest=examples/"harvest"
    harvest.mkdir(exist_ok=True)
    shutil.copyfile(orig/'local/parse.rs',harvest/'parse.rs')
    shutil.copyfile(orig/'local/apple.rs',harvest/'apple.rs')
    (harvest/'release.rs').write_text((orig/'local/release.rs').read_text()+'\n'+Path("oracle/capture.rs").read_text())
    local_tests=(orig/'local/tests.rs').read_text()
    cases=re.findall(r'(?m)^fn (\w+)\(\) \{',local_tests)
    assert len(cases)==12
    (harvest/'tests.rs').write_text(local_tests.replace("#[test]","")+"\npub(super) fn run(){"+''.join(n+'();' for n in cases)+"}\n")
    source=local.replace("#[cfg(test)]\n","").replace("mod release;","pub(crate) mod release;").replace("use release::release_for;","use release::capture as release_for;")
    (harvest/'mod.rs').write_text(source+"\npub(crate) fn run_tests(){tests::run()}\n")
    shutil.copyfile(orig/'local/parse.rs',examples/'reference.inc')
    shutil.copyfile('oracle/adapter/wire.rs',examples/'wire.inc')
    shutil.copyfile('oracle/adapter/rows.rs',examples/'rows.inc')
    shutil.copyfile('oracle/vectors.rs',examples/'vectors.rs')
    shutil.copyfile("oracle/surface.rs",examples/"surface.rs")
    surface=cargo('run','-q','-p','exact-module-schema','--example','surface')
    raw=cargo('run','-q','-p','exact-module-schema','--example','vectors')
    Path('oracle/vectors.jsonl').write_text(raw)
    vectors=[json.loads(line) for line in raw.splitlines()]
    tests=[replay(i,v) for i,v in enumerate(vectors)]
    test=d/'replay.lsrk'
    test.write_text(body+'\n'+'\n'.join(tests))
    verdict=json.loads(run(laser,'test',test,'--json'))
    assert verdict['ok'] and verdict['passed']==len(tests)>0
    assert set(verdict['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    stage.update(arms=verdict['arms'],passed=len(tests),sha256=hashlib.sha256(raw.encode()).hexdigest(),refused={})
    print('Three arms',len(tests),flush=True)
    for line in Path('oracle/mutations').read_text().splitlines():
        job,old,new=line.split('\t')
        part=select(body,job)
        assert old in part,old
        m=d/'mutant.lsrk'
        m.write_text(part.replace(old,new,1)+'\n'+'\n'.join(t for t,v in zip(tests,vectors) if v[0]==job))
        stage['refused'][line]=run(laser,'test',m,'--json',mutation=True)
    print('Mutations refused',len(stage['refused']),flush=True)
    stage=report['rung1']=dict(commands=[])
    for target in ['native64','wasm32']:
        stage[target]=proof(target)
    build()
    run(laser,'build',test,'--release','--lean','--target=wasm32','-o','schema.wasm')
    wasm=run('node',root/'oracle/wasm.js','schema.wasm')
    assert int(wasm.split()[-1])==len(tests)
    stage['wasm_passed']=len(tests)
    print(stage['native64'],wasm,flush=True)
    evidence.write_text(json.dumps(report,indent=2)+'\n')

if bench:
    import statistics
    build()
    (examples/'baseline.rs').write_text('#[path="'+str(d/'schema.rs')+'"] mod k;\n'+Path('oracle/bench.rs').read_text())
    cargo('rustc','--release','-p','exact-module-schema','--example','baseline','--','-Lnative='+str(d),'-lstatic=schema')
    exe=Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/baseline'
    def sample(arm):
        p=subprocess.run(['/usr/bin/time','-l',exe,arm],capture_output=True,text=True,check=True)
        return [int(p.stdout),int(re.search(r'(\d+)\s+maximum resident set size',p.stderr)[1])]
    arms=['rust','k']
    for a in arms: sample(a)
    pairs=[{a:sample(a) for a in arms[::1 if i%2 else -1]} for i in range(7)]
    result=dict(workload='pascal_slug 5 names x 100000',units=['elapsed_ns','peak_process_rss_bytes'],
                pairs=pairs,medians={a:[statistics.median(p[a][i] for p in pairs) for i in range(2)] for a in arms})
    print(json.dumps(result,indent=2))
    Path('oracle/baseline.json').write_text(json.dumps(result,indent=2)+'\n')

if not bench:
    from adapter.overlay import install
    stage=report['rung3']=dict(commands=[],scope='original tests through K over typed loans and host request dispatch')
    run('rustc','--edition=2021','--crate-name','schema_k','--crate-type=rlib',d/'schema.rs',
        '-Lnative='+str(d),'-lstatic=schema','-o',d/'libschema_k.rlib',cwd=work)
    try:
        install(src,orig,root/'oracle/adapter')
        for name in ("tests.rs","local/tests.rs"):
            assert (src/name).read_bytes()==(orig/name).read_bytes()
        for name in ("lib.rs","predicates.rs","local.rs","local/parse.rs","local/release.rs"):
            rewritten=(src/name).read_text()
            for term in ("toml::from_str","contract_syntax::","Sha256::","plan.package_extensions()"):
                assert term not in rewritten,(name,term)
        for p in orig.rglob('*.rs'):
            if '#[cfg(test)]' in p.read_text() or p.name=='tests.rs':
                a=p.read_text().split('#[cfg(test)]')[-1]
                b=(src/p.relative_to(orig)).read_text().split('#[cfg(test)]')[-1]
                if p.name in ['lib.rs','local.rs']:
                    assert 'mod tests;' in a and 'mod tests;' in b
                    continue
                assert a==b,p
        (crate/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(d)+'");}\n')
        os.environ['RUSTFLAGS']='-Ldependency='+str(d)+' --extern schema_k='+str(d/'libschema_k.rlib')
        observed=cargo('run','-q','-p','exact-module-schema','--example','surface')
        assert surface==observed and len(surface.splitlines())==16
        stage["surface_outputs"]=16
        stage["surface_sha256"]=hashlib.sha256(observed.encode()).hexdigest()
        for pkg in ['exact-module-schema','exact-module-receipts']:
            output=cargo('test','--lib','-p',pkg)
            names=re.findall(r'test (\S+) \.\.\. ok',output)
            assert len(names)==int(re.search(r'test result: ok. (\d+) passed',output)[1])>0
            stage[pkg]=names
            print(pkg,len(names),flush=True)
        evidence.write_text(json.dumps(report,indent=2)+'\n')
    finally:
        shutil.copytree(orig,src,dirs_exist_ok=True)
        (crate/'build.rs').unlink(missing_ok=True)
        (src/'k.rs').unlink(missing_ok=True)
        (src/'k/wire.rs').unlink(missing_ok=True)
        (src/'k/rows.rs').unlink(missing_ok=True)
        (src/'local/host.rs').unlink(missing_ok=True)
