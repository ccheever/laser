from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import hashlib, json, os, platform, re, shutil, subprocess, sys
from join import src, library, parts
from focus import focus
from replay import replay
from campaign import sample

env = os.environ
native_only = sys.argv[1:]==['k']
if not native_only:
    tree = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target/('sources-k' if native_only else 'sources-check')
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
oracle = src/'oracle'
if not __debug__:
    sys.exit('Python assertions are required for checking the port')

def run(*cmd, cwd=work, log='run', reject=False):
    p = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/(log+'.log')).write_text(p.stdout)
    if (p.returncode != 0) != reject:
        print(p.stdout[-3000:])
        sys.exit(f'{log} unexpected status {p.returncode}')
    return p.stdout

def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()

def private():
    s = (tree/'contract/lower/src/fetches.rs').read_text()
    helper = s[s.index('fn pointer_ok('):s.index('#[cfg(test)]')]
    cases = re.findall(r'pointer_ok\(("[^"]*")\)', s[s.index('mod tests'):])
    assert len(cases) == 5
    helper += "fn pointer_cases() -> Vec<&'static str> {vec![" + ','.join(cases) + "]}\n"
    (work/'private.rs').write_text(helper)
    tests=s[s.index('mod tests'):]
    helpers=s[s.index('fn expressions('):s.index('/// Whether `name`')]
    for name,inputs in [
        ('origin',re.findall(r'origin\(("[^"]*")\)',tests)+re.findall(r'"[^"]*"',tests[tests.index('fn a_serving'):tests.index('] {',tests.index('fn a_serving'))])+['"/"','"/a\\u{a0}"','"/\\u{80}x"','"/a b"']),
        ('expression',re.findall(r'expressions\(("[^"]*")\)',tests))]:
        helpers+=f"fn {name}_inputs() -> Vec<&'static str> {{vec![" + ','.join(inputs) + "]}\n"
    served=(tree/'contract/lower/tests/served_lowering.rs').read_text()
    helpers+=served[served.index('const SINGLE_REPLY_USES'):served.index('#[test]',served.index('const SINGLE_REPLY_USES'))]
    (work/'products.contract').write_text(served.split('const PRODUCTS: &str = r#"')[1].split('"#;')[0])
    (work/'fetch_private.rs').write_text(helpers)
    shutil.copyfile(oracle/'adapter/pack.rs',work/'pack.rs')
    shutil.copyfile(oracle/'fetch.rs',work/'fetch.rs')

def driver(name, *args):
    shutil.copyfile(oracle/(name+'.rs'), work/(name+'.rs'))
    run('rustc','--edition=2024','-O','-Cpanic=abort',name+'.rs','-o',name,*args,log=name+'-compile')

def parity(code, name='suite', reject=False):
    (work/(name+'.lsrk')).write_text(code)
    return run(laser,'test',name+'.lsrk',log=name,reject=reject)

def base_versions():
    published=sorted(p for p in (src.parents[2]/'base/snapshot').iterdir() if p.name.isdigit())
    copies=sorted((src/'vendor/base').glob('*.lsrk'))
    copies.extend(src.parent/'vendor/base'/(name+'.lsrk') for name in ('fields','text','checksum','radix','cursor'))
    versions={}
    for path in copies:
        data=path.read_bytes()
        matches=[v.name for v in published if (v/path.name).is_file() and (v/path.name).read_bytes()==data]
        key=str(path.relative_to(src.parent))
        print(key, 'base snapshots', ','.join(matches) or 'none', file=sys.stderr)
        assert matches and matches[-1]==published[-1].name, f'Refresh {key} from {published[-1]}'
        versions[key]=matches[-1]
    return versions

snapshots=base_versions()
code = library()
(work/'sources.lsrk').write_text(code)
if not native_only:
    private()
if sys.argv[1:] not in ([],['k'],['bench'],['harvest']):
    sys.exit('usage: ./check.sh [k|bench|harvest]')
if sys.argv[1:] == ['harvest']:
    pass
else:
    proof=run(laser,'verify','sources.lsrk','--lean',log='lean')
    a,t=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',proof).groups())
    print('Lean',a,t,flush=True)
    run(laser,'build','sources.lsrk','--release','--lean','--static-lib','libsources.a','--emit-abi','abi',log='native')
    if native_only:
        run(laser,'build','sources.lsrk','--target=wasm32','--release','--lean',
            '--wasm-export','laser_cl_sources_pointer_ok',log='production-wasm')
        print('Built native and Wasm from K only',flush=True)
        sys.exit(0)
    if sys.argv[1:]==['bench']:
        driver('bench','-L.','-lstatic=sources')
        print('RFC6901 pointer set, Rust ns, K ns, accepted')
        measure="""
import resource, subprocess, sys
subprocess.run(['./bench'],check=True)
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print('peak_rss_kib='+str(rss//1024 if sys.platform=='darwin' else rss))
"""
        print(run(sys.executable,'-B','-c',measure,log='bench'))
        sys.exit(0)

cargo=['cargo','build','--offline','--locked','--release','-p','contract-lower','-p','contract-syntax','-p','contract-types','-p','exact-plan','-p','serde_json']
cargo.append('--message-format=json')
report=run(*cargo,cwd=tree,log='reference')
artifacts={}
directories=set()
for line in report.splitlines():
    if not line.startswith('{'):continue
    item=json.loads(line)
    if item.get('reason')!='compiler-artifact':continue
    for path in map(Path,item['filenames']):
        if path.suffix in ('.rlib','.so','.dylib'):
            directories.add(path.parent)
        if path.suffix=='.rlib':
            crate=item['target']['name']
            if crate not in artifacts or path.name==f'lib{crate}.rlib':
                artifacts[crate]=path
deps=[]
for d in sorted(directories):
    deps.extend(['-L', f'dependency={d}'])
for crate in ['contract_lower','contract_syntax','contract_types','contract_analyze','exact_plan','serde_json']:
    deps.extend(['--extern',f'{crate}={artifacts[crate]}'])
shutil.copyfile(tree/'contract/lower/src/root_names.rs',work/'root_names.rs')
shutil.copyfile(oracle/'roots.rs',work/'roots.rs')
for name in ['timers','pages','tools']:
    shutil.copyfile(tree/('contract/lower/src/'+name+'.rs'),work/(name+'.rs'))
shutil.copyfile(oracle/'fixtures.rs',work/'fixtures.rs')
surface=(tree/'contract/lower/src/surface_signatures.rs').read_text()
(work/'surface.rs').write_text(surface[:surface.index('impl Lowerer')]+(oracle/'surfaces.rs').read_text())
shutil.copyfile(oracle/'tool_cases.rs',work/'tool_cases.rs')
fetch=(tree/'contract/lower/src/fetches.rs').read_text()
served=(tree/'contract/lower/tests/served_lowering.rs').read_text()
lines=['']
for start,stop in [('fn paging_refusals_name_the_fix','let duplicate ='),('fn paging_forms_format_and_lower','for order in')]:
    block=served[served.index(start):]
    for v in re.findall(r'"(?:[^"\\]|\\.)*"',block[:block.index(stop)]):
        if v.startswith('"  '):
            line=json.loads(v)
            if 'forms_format' in start:
                line='  pointer "/items"\n'+line
            lines.append(line)
for value in ['text/event-stream',' Text/Event-Stream; charset=utf-8 ','application/json','application/json, text/event-stream','text/event-streaming']:
    assert '"'+value+'"' in served
    lines.append(f'  header "aCcEpT" "{value}"\n')
for items,cursor in [('', '/next'),('/a','/a'),('/a','/a/b'),('/a/b','/a')]:
    lines.append(f'  pointer "{items}"\n  next from "{cursor}" query "cursor"\n')
lines+=['  method "POST"\n  body '+v+'\n' for v in ['json','"json"']]
lines+=['  method "GET"\n  body json\n','  body json\n','  pointer "/a~"\n','  method "GET"\n  graphql "{ items }"\n','  graphql "{ query }"\n','  pointer "/a"\n  pointer "/b"\n  pointer "/c"\n','  next "/next"\n']
helpers="fn served_lines() -> Vec<&'static str>{vec!["+','.join(map(json.dumps,lines))+"]}\n"
(work/'requests.rs').write_text(fetch[:fetch.index('type Signatures')]+fetch[fetch.index('fn pointer_ok'):fetch.index('#[cfg(test)]')]+helpers+(oracle/'requests.rs').read_text())
modules=(tree/'contract/lower/src/module_sources.rs').read_text()
selection=modules[modules.index('let mut sources'):modules.index('let fetches')]
selection=selection.replace('let views = crate::native_typed::used_extensions(&self.cx, view);','')
(work/'module_private.rs').write_text(modules[modules.index('pub(crate) fn mark_compiled_effects'):] +
    "impl Lowerer<'_>{fn selection(&self,file:&File,root_types:&ComponentTypes,views:Vec<String>)->Result<Vec<String>,Vec<LowerError>>{" +selection+"Ok(sources.into_keys().collect())}}")
shutil.copyfile(oracle/'modules.rs',work/'modules.rs')
launch=(tree/'contract/lower/src/resource_args.rs').read_text()
plan=(tree/'plan/tests/launch_set.rs').read_text()
cases=re.findall(r'readonly\(\s*("(?:[^"\\]|\\.)*")',plan[plan.index('fn graphql_readonly_document'):])
assert len(cases)>=8
(work/'launch_private.rs').write_text("fn plan_cases()->Vec<&'static str>{vec!["+','.join(cases)+"]}\nimpl Request<'_>{"+launch[launch.index('    fn keep_identity('):])
shutil.copyfile(oracle/'adapter/graph.rs',work/'graph.rs')
shutil.copyfile(oracle/'resources.rs',work/'resources.rs')
def reference_probes():
    # Reuse the *same* extra test source for the Rust baseline and the K build.
    pages=(tree/'contract/cli/tests/pages.rs').read_text()
    feed=pages[pages.index('const FEED:'):pages.index('fn ops(')]
    probe=feed+(oracle/'probe.rs').read_text()
    (work/'sources_adapter.rs').write_text(probe)
    baseline=re.sub(r'include_str!\(\s*"([^"]+)"\s*\)',
        lambda m:'include_str!('+json.dumps(str((tree/'contract/lower/tests'/m[1]).resolve()),ensure_ascii=False)+')',probe)
    # Release dependencies at this pin use panic=abort. Invoke the test
    # functions directly so the baseline does not need an unwinding harness.
    names=re.findall(r'#\[test\]\s*fn (\w+)\(\)',baseline)
    assert names and baseline.count('#[test]')==len(names)
    main='fn main(){\n'+''.join(f'{name}(); println!("passed {name}");\n' for name in names)+'}\n'
    (work/'baseline.rs').write_text(baseline.replace('#[test]','')+main)
    run('rustc','--edition=2024','-Cpanic=abort','baseline.rs','-o','baseline',*deps,log='baseline-compile')
    rustprobes=run('./baseline',log='baseline')
    assert re.findall(r'^passed (\w+)$',rustprobes,re.M)==names
    print('Unmodified Rust probes',len(names),flush=True)
pool=ThreadPoolExecutor(max_workers=1)
if sys.argv[1:]!=['harvest']:
    baseline_result=pool.submit(reference_probes)
driver('vectors',*deps)
raw=run('./vectors',log='vectors')
if sys.argv[1:]==['harvest']:
    print(raw,end='')
    sys.exit(0)
assert raw==(oracle/'vectors.tsv').read_text(), 'Rust vector drift'
tests=replay(raw)
# The isolated Rust build uses the generated static library. The parity
# builds that run alongside it have different input and output names.
(work/'reference.rs').write_text(fetch[:fetch.index('type Signatures')].replace('    paging: Option<Paging>,','    pub(crate) paging: Option<Paging>,')+fetch[fetch.index('fn pointer_ok'):fetch.index('#[cfg(test)]')])
driver('generated',*deps,'-L.', '-lstatic=sources')
generated=run('./generated',log='generated')
print(generated,flush=True)
generated_count=int(re.search(r'(\d+) generated cases per entry',generated)[1])
assert generated_count>=1_000_000
baseline_result.result()
integrated=pool.submit(run,sys.executable,'-B',oracle/'adapter/run.py',log='adapter')
result=parity(code+tests)
print(result[-320:],flush=True)
n,m=map(int,re.search(r'(\d+)/(\d+) passed',result).groups())
assert n==m and n and '3-arm parity' in result
(work/'tests.lsrk').write_text(tests)
mutations=[line.split('\t') for line in (oracle/'seeds.tsv').read_text().splitlines()]
assert set(parts)=={stem for stem,_,_ in mutations}
for i,(stem,before,after) in enumerate(mutations):
    source=(src/(stem+'.lsrk')).read_text()
    # Anchor repeated conditions to the next statement in the same function.
    before,after=(s.replace(r'\n','\n') for s in (before,after))
    assert source.count(before)==1 and code.count(source)==1,stem
    mutated=code.replace(source,source.replace(before,after))
    output=parity(focus(mutated+tests,stem),'fault'+str(i),True)
    assert 'FAIL test_cl_' in output,output[-500:]
    print('Refused',stem,flush=True)
pins=dict(laser=env.get('K_PIN') or env['LASER_PIN'],exact3=env['EXACT3_PIN'])
ev=dict(pins=pins,base=snapshots,release_lto=env["CARGO_PROFILE_RELEASE_LTO"],host=platform.platform(),rust=run('rustc','--version',cwd=tree).strip(),
    compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),source_sha256=digest(code),
    rung1=dict(commands=['laser verify sources.lsrk --lean','laser build sources.lsrk --release --lean --static-lib libsources.a --emit-abi abi'],approved=a,residual=t-a),
    rung2=dict(commands=[' '.join(cargo),'./vectors','laser test suite.lsrk','laser test faultN.lsrk'],vectors=len(raw.splitlines()),sha256=digest(raw),passed=n,mutations=len(mutations),refused=[row[0] for row in mutations],seeds_sha256=digest((oracle/'seeds.tsv').read_text())))
wasm=(code+tests).replace('pub fn test_cl_', '@export_abi\npub fn test_cl_')
(work/'wasm.lsrk').write_text(wasm)
exports=re.findall(r'^pub fn (test_cl_\w+)\(',wasm,re.M)
assert len(exports)==n
run(laser,'build','wasm.lsrk','--target=wasm32','--release','--lean',
    *[x for f in exports for x in ('--wasm-export','laser_'+f)], log='wasm')
print(run('node',oracle/'wasm.js',str(n),log='node'),flush=True)
ev['wasm']=dict(commands=['laser build wasm.lsrk --target=wasm32 --release --lean with all test exports','node oracle/wasm.js '+str(n)],passed=n)
integrated.result()
pool.shutdown()
ev['rung2']['generated']=dict(command='./generated',per_entry=generated_count,entries=['pointer','expressions','header_secrets','grant','check','readonly_graphql_document','substitute','compiled_effects'])
timings=re.findall(r'^json-us (\d+) (asc|desc) (\d+) (\d+) (\d+) (\d+)$',generated,re.M)
assert len(timings)==10
ev['rung2']['json_min_us']=[dict(keys=int(n),order=order,bytes=int(size),rust_rewrite=int(rust),
    k_substitute=int(sub),k_rewrite=int(mark)) for n,order,size,rust,sub,mark in timings]
ev['rung2']['paging_byte_pairs']=int(re.search(r'(\d+) paging byte pairs',generated)[1])
ev['rung2']['request_reasons']=list(map(int,re.findall(r'\d+',re.search(r'request reasons (.*)',generated)[1])))
ev['rung2']['request_orders']=json.loads('['+re.search(r'request orders \{(.*)\}',generated)[1]+']')
# Update 6 preserves each sweep until the implementation or its actual
# focused test program (including all selected vectors) changes.
archive=json.loads((oracle/'kmutate-inputs.json').read_text())
recorded=archive['inputs']
assert set(recorded)==set(parts)
assert archive['sample_sha256']==digest((oracle/'kmutate.tsv').read_text())
changed=[]
for stem in parts:
    source_hash=digest((src/(stem+'.lsrk')).read_text())
    # Pruning unrelated empty batches can leave extra blank lines at EOF.
    replay_hash=digest(focus(code+tests,stem).rstrip('\n'))
    previous=recorded[stem]
    if (previous['source'],previous['replay'])!=(source_hash,replay_hash):
        changed.append(stem)
        recorded[stem]=dict(compiler=pins['laser'],replay=replay_hash,source=source_hash)
fresh={}
campaign=dict(file='oracle/kmutate.tsv',sha256=archive['sample_sha256'],rerun=changed)
if changed:
    if not (src.parents[4]/'crates/laser-pilot/Cargo.toml').is_file() or not shutil.which('kmutate'):
        sys.exit(f'Changed mutation inputs {changed} need kmutate in a full compiler checkout')
    env.update(CL_FAULTS='40', CL_JOBS='2')
    run(sys.executable,'-B',oracle/'mutate.py',*changed,log='campaign')
    fresh={stem:target/'sources-mutation'/(stem+'.tsv') for stem in changed}
    campaign['command']='CL_FAULTS=40 CL_JOBS=2 python3 -B oracle/mutate.py '+' '.join(changed)
campaign.update(sample(fresh),compiler_by_file={name:r['compiler'] for name,r in recorded.items()})
(work/'kmutate-inputs.json').write_text(json.dumps(archive,indent=2)+'\n')
ev['rung2']['sampled_campaign']=campaign
print('Validated kmutate sample. Reran',changed,flush=True)
ev['rung2']['rust_baseline']=['rustc --edition=2024 -Cpanic=abort baseline.rs with Cargo artifacts','./baseline']
ev['rung3']=json.loads((work/'integration.json').read_text())
print((work/'adapter.log').read_text(),flush=True)
(work/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
