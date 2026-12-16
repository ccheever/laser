from pathlib import Path
import json, os, platform, subprocess, sys, re, shutil
root = Path.cwd()
name = root.name
pkg = {'data':'caltrain-data','vim':'exact-vim','llp':'llp-terminal','harness':'harness-terminal'}[name]
build_only=sys.argv[1:]==['build']
rust = Path(os.environ['RUST_TREE']).resolve() if not build_only else None
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = target / ('app-' + pkg)
work.mkdir(parents=True,exist_ok=True)
laser = os.environ['LASER']
bench = 'bench' in sys.argv
e = dict(compiler=None,
         exact3=os.environ['EXACT3_PIN'],
         host=platform.platform(),rungs={'1':[], '2':[], '3':[]})
from verify_vendor import verify_vendor
e["vendor"] = verify_vendor()
import sweep_inputs
e["mutation_sweeps"] = sweep_inputs.verify()
def save():
    if not bench and not build_only:
        (work/'evidence.json').write_text(json.dumps(e,indent=2)+'\n')
def run(level,*cmd,cwd=work,refuse=False):
    cmd=list(map(str,cmd))
    p=subprocess.run(cmd,cwd=cwd,text=True,capture_output=True)
    log=p.stdout+p.stderr
    short=' '.join(cmd).replace(laser,'laser').replace(str(root),'.').replace(str(work),'$WORK').replace(str(rust),'$RUST_TREE').replace(str(target),'$CARGO_TARGET_DIR').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    row=dict(command=short,exit=p.returncode)
    if refuse: row['expected']='test failure'
    row['counts']=[x.split(' in ')[0] for x in log.splitlines() if x.startswith(('3-arm','test result:','matched ','replayed '))]
    e['rungs'][str(level)].append(row)
    ok=p.returncode==0 if not refuse else p.returncode!=0 and 'FAIL test_' in log
    if not ok: row['output']=log[-1600:]
    print(short[:95],*row['counts'],flush=True)
    save()
    if not ok: raise SystemExit(log[-3000:])
    return p.stdout

def audit(s):
    names=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_][A-Za-z_0-9]*)',s,re.M)
    duplicates={name for name in names if names.count(name)>1}
    if duplicates: raise SystemExit(f'duplicate declarations: {duplicates}')
    return len(names)

if not build_only:
    e['compiler']=os.environ.get('LASER_PIN') or os.environ['K_PIN']
    e['compiler_command']='LASER_PIN or K_PIN from the compiler environment'
    if not re.fullmatch('[a-f0-9]{40}',e['compiler']): raise SystemExit('invalid compiler pin')
    source=Path(laser).resolve().parent
    if (source.parent.parent/'.git').exists():
        head=subprocess.check_output(['git','-C',source,'rev-parse','HEAD'],text=True).strip()
        if e['compiler']!=head: raise SystemExit('compiler checkout disagrees with pin')
        e['compiler_checkout']=head
    e['rustc']=run(2,'rustc','--version',cwd=rust).strip()
    if not e['rustc'].startswith('rustc 1.100.1 '): raise SystemExit(e['rustc'])
base=Path('vendor/base/006/text.lsrk').read_text()
base+='\n'+Path('vendor/base/006/checksum.lsrk').read_text()
body='\n'.join(Path(x+'.lsrk').read_text() for x in Path('order').read_text().split())
src=base+'\n'+body
e['declarations']=audit(src)
(work/'app.lsrk').write_text(src)
v=json.loads(run(1,laser,'verify','app.lsrk','--lean','--json'))
e['lean']=dict(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites'],functions=v['verified_fns'])
run(1,laser,'build','app.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libapp.a')
os.environ['APP_BINDINGS']=str(work/'abi/app.rs')
mdfiles="offsets video unicode base block dest inline url segment style json atoms pieces reply wire values edit newline selection stream entry"
(work/'md.lsrk').write_text(src+'\n'+'\n'.join(Path('vendor/markdown/'+x+'.lsrk').read_text() for x in mdfiles.split()))
e['joined_declarations']=audit((work/'md.lsrk').read_text())
md=json.loads(run(1,laser,'build','md.lsrk','--release','--lean','--emit-abi','md','--static-lib','libmd.a','--json'))
e['with_markdown']=dict(approved=md['lean_approved'],residual=md['lean_total']-md['lean_approved'])
if build_only: sys.exit()

packages=['caltrain-data','caltrain','exact-vim','llp-terminal','harness-terminal']
cargo=['cargo','test','--offline','--locked','--no-run','--message-format=json']
for package in packages: cargo+=['-p',package]
if bench: cargo+=['--config','profile.dev.package."'+pkg+'".opt-level=3']
artifacts=[json.loads(line) for line in run(2,*cargo,cwd=rust).splitlines()]
libs={}
for a in artifacts:
    for f in a.get('filenames',[]):
        if f.endswith('.rlib'): libs[a['target']['name']]=f
depdir=work/'deps'
if depdir.exists(): shutil.rmtree(depdir)
depdir.mkdir()
for a in artifacts:
    for f in a.get('filenames',[]):
        if f.endswith(('.rlib','.so','.dylib')):
            (depdir/Path(f).name).symlink_to(f)

def compile_rs(path,dest,crates,*args):
    cmd=['rustc','--edition=2021','-O',path,'-L', 'dependency='+str(depdir),'-o',dest,*args]
    for c in crates: cmd+=['--extern',c+'='+libs[c]]
    run(3 if 'adapter' in str(path) or '--test' in args or dest in ('through_k','interactive') else 2,*cmd)
deps=[pkg.replace('-','_')]+(['exact_data_seam'] if name=='data' else [])
deps+=['exact_terminal','exact_plan','png']
if name=='harness': deps+=['exact_markdown']
for key in ['ANTHROPIC_API_KEY','OPENROUTER_API_KEY','OPENAI_API_KEY','OLLAMA_HOST']: os.environ.pop(key,None)
refdeps=deps.copy()
if not bench:
    compile_rs(root/'oracle/limits.rs','limits',[],'--test')
    run(2,'./limits')
compile_rs(root/'oracle/ref.rs','reference',deps)
vectors=run(2,'./reference')
(work/'vectors.txt').write_text(vectors)
if Path('oracle/vectors.txt').read_text() != vectors:
    import difflib
    raise SystemExit('reference changed, inspect '+str(work/'vectors.txt')+'\n'+
        ''.join(difflib.unified_diff(Path('oracle/vectors.txt').read_text().splitlines(True),vectors.splitlines(True)))[:1600])
if bench:
    compile_rs(root/'oracle/bench.rs','bench',deps,'-L','.','-lstatic=app')
    # Measure only the benchmark child, independently of Cargo or the compiler.
    probe = '''
import resource, subprocess, sys
subprocess.run(['./bench'],check=True)
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print('VmHWM:',rss//1024 if sys.platform=='darwin' else rss,'KiB')
'''
    print(run(2,'python3','-c',probe))
    sys.exit()
source=(rust/'apps/harness/src/keys.rs').read_text()
parse=source[source.index('fn parse('):source.index('impl Keys {')]
(work/'parse.inc').write_text('use std::collections::BTreeMap;\n'+parse)
os.environ['PARSE_ORACLE']=str(work/'parse.inc')
# Use the exact text transformation from write_line, omitting only filesystem I/O.
rewrite = source[source.index('    let mut lines: Vec<String>'):source.index('    let fail = |e: std::io::Error')]
(work/'rewrite.inc').write_text('fn rewrite(old:&str,name:&str,value:&str)->String {\n'+rewrite+'    text\n}\n')
os.environ['REWRITE_ORACLE']=str(work/'rewrite.inc')
compile_rs(root/'oracle/generated.rs','generated',deps,'-L','.','-lstatic=app')
generated=run(2,'./generated')
e['generated']=generated.strip()
if int(generated.split()[1])<1_000_000: raise SystemExit(generated)
save()
test='\npub fn test_vectors() -> bool:\n'
# '#adapter' lines echo an adapter answer and are compared only through it.
for i,line in enumerate(v for v in vectors.splitlines() if not v.startswith('#')):
    if i<2: test+='\tif not ('+line+'): return false\n'
    else: test+=f'\npub fn test_case_{i}() -> bool:\n\treturn '+line+'\n'
test=test.replace('\n\npub fn test_case_2()', '\n\treturn true\n\npub fn test_case_2()')
e['vectors']=sum(not v.startswith('#') for v in vectors.splitlines())
e['adapter_lines']=sum(v.startswith('#') for v in vectors.splitlines())
if Path('oracle/test.lsrk').exists(): test+=Path('oracle/test.lsrk').read_text()
audit(src+test)
(work/'tests.lsrk').write_text(src+test)
result=run(2,laser,'test','tests.lsrk','--native-timeout-ms','3600000')
e['parity_tests']=int(re.search(r'(\d+)/\d+ passed',result).group(1))
run(2,laser,'build','tests.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=1048576')
wasm=run(2,'node',root/'oracle/wasm.js')
if 'matched '+str(e['parity_tests'])+' Wasm tests' not in wasm: raise SystemExit(wasm)
for line in Path('oracle/mutations').read_text().splitlines():
    before,after=line.split('|')
    assert before in body
    (work/'mut.lsrk').write_text(base+'\n'+body.replace(before,after,1)+test)
    run(2,laser,'test','mut.lsrk','--native-timeout-ms','3600000',refuse=True)
    e['rungs']['2'][-1]['mutation']=line
e['mutations']=len(Path('oracle/mutations').read_text().splitlines())
save()

# Compile the unchanged suites with just this library replaced, using the
# locked Cargo build's exact dependency artifacts and generated product links.
app=rust/'apps'/('caltrain/data' if name=='data' else name)
os.environ.update(CARGO_MANIFEST_DIR=str(app),TEST_DIR=str(work))
adapter=root/'oracle/adapter/lib.rs'
def tests(src,crates,*args):
    compile_rs(src,'suite',crates,'--test',*args)
    run(3,'./suite','--test-threads=1')
def replace(crate,source,crates,*args):
    dest='lib'+crate+'.rlib'
    compile_rs(source,dest,crates,'--crate-name',crate,'--crate-type=rlib',*args)
    libs[crate]=str(work/dest)
    # A run stopped part-way can leave the link behind.
    (depdir/dest).unlink(missing_ok=True)
    (depdir/dest).symlink_to(work/dest)
link=['-L','.','-lstatic=md']
os.environ['APP_BINDINGS']=str(work/'md/md.rs')
for a in artifacts:
    if a['reason']=='build-script-executed' and (Path(a['out_dir'])/'terminal_links.rs').exists() and pkg in a['package_id']:
        os.environ['OUT_DIR']=a['out_dir']
deps=['exact_plan','exact_terminal','contract']
crate=pkg.replace('-','_')
replace(crate,adapter,deps,*link)
# The adapter's own test: session loans stay bounded over many completions.
compile_rs(adapter,'adapter_units',deps,'--test',*link)
run(3,'./adapter_units','--test-threads=1')
tests(next((app/'tests').glob('*.rs')),deps+[crate])

compile_rs(app/'src/main.rs','interactive',deps+[crate],'-L','.')

# Repeat the same Rust input generator through the integrated public API.
compile_rs(root/'oracle/ref.rs','through_k',refdeps,'-L','.')
actual=run(3,'./through_k')
if actual!=vectors:
    import difflib
    raise SystemExit(''.join(difflib.unified_diff(vectors.splitlines(True),actual.splitlines(True)))[:1600])
e['adapter_vectors']=len(actual.splitlines())
save()

# Compile one separate adapter with dormant early returns. The non-fault
# replay must still agree. Activate one return at a time, before K runs.
fault_dir=work/'early'
if fault_dir.exists(): shutil.rmtree(fault_dir)
shutil.copytree(root/'oracle/adapter', fault_dir)
early=Path('oracle/early.tsv').read_text().splitlines()
import call_probe
required, substitutes = call_probe.prepare(root, work, name, early)
crate=pkg.replace('-','_')
actual_deps=['exact_data_seam'] if name=='data' else deps
out=fault_dir/('lib'+crate+'.rlib')
compile_rs(fault_dir/'lib.rs',out,actual_deps,'--crate-name',crate,'--crate-type=rlib',*link)
libs[crate]=str(out)
compile_rs(root/'oracle/ref.rs','early_replay',refdeps,'-L','.','--cfg','through_k')
suites=[]
# Run the unchanged Rust suite on the observed copy.
compile_rs(next((app/'tests').glob('*.rs')),'early_suite',deps+[crate],'--test','-L','dependency='+str(fault_dir))
suites.append(['./early_suite','--test-threads=1','--nocapture'])
e['adapter_calls'] = call_probe.compare(work, vectors, required, substitutes, suites)
save()
e['early_returns']=[]
for spec in ['']+early:
    env=os.environ.copy()
    env.pop('ORACLE_RETURN',None)
    if spec: env['ORACLE_RETURN']='::'.join(spec.split('\t')[:2])
    result=subprocess.run(['./early_replay'],cwd=work,env=env,capture_output=True,text=True,timeout=120)
    equal=result.returncode==0 and result.stdout==vectors
    if equal==bool(spec):
        raise SystemExit('unexpected adapter result '+spec+'\n'+result.stderr[-500:])
    if spec: e['early_returns'].append(dict(method=env['ORACLE_RETURN'],exit=result.returncode,matched=equal))
print('rejected',len(e['early_returns']),'adapter early returns')
save()
