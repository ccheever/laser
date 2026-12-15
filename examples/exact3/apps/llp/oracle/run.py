from pathlib import Path
import json, os, platform, subprocess, sys, re, shutil
root = Path.cwd()
name = root.name
pkg = {'data':'caltrain-data','vim':'exact-vim','llp':'llp-terminal','harness':'harness-terminal'}[name]
rust = Path(os.environ['RUST_TREE']).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = target / ('app-' + pkg)
work.mkdir(exist_ok=True)
laser = os.environ['LASER']
bench = 'bench' in sys.argv
e = dict(compiler='dc92ac9bdf9c69cb80b57c2959c232341494323a',
         exact3='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
         host=platform.platform(),rungs={'1':[], '2':[], '3':[]})
def save():
    if not bench:
        Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
def run(level,*cmd,cwd=work,refuse=False):
    cmd=list(map(str,cmd))
    p=subprocess.run(cmd,cwd=cwd,text=True,capture_output=True)
    log=p.stdout+p.stderr
    short=' '.join(cmd).replace(laser,'laser').replace(str(root),'.').replace(str(work),'$WORK').replace(str(rust),'$RUST_TREE').replace(str(target),'$CARGO_TARGET_DIR')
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
os.environ['RUSTUP_TOOLCHAIN']=subprocess.check_output(['rustup','show','active-toolchain'],cwd=rust,text=True).split()[0]
def compile_rs(path,dest,crates,*args):
    cmd=['rustc','--edition=2021','-O',path,'-L', 'dependency='+str(depdir),'-o',dest,*args]
    for c in crates: cmd+=['--extern',c+'='+libs[c]]
    run(3 if 'adapter' in str(path) or '--test' in args else 2,*cmd)
deps=[pkg.replace('-','_')]+(['exact_data_seam'] if name=='data' else [])
deps+=['exact_terminal','exact_plan']
compile_rs(root/'oracle/ref.rs','reference',deps)
vectors=run(2,'./reference')
Path('oracle/vectors.txt').write_text(vectors)
base=Path('vendor/base/002/text.lsrk').read_text()
body='\n'.join(Path(x+'.lsrk').read_text() for x in Path('order').read_text().split())
src=base+'\n'+body
(work/'app.lsrk').write_text(src)
v=json.loads(run(1,laser,'verify','app.lsrk','--lean','--json'))
e['lean']=dict(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites'],functions=v['verified_fns'])
run(1,laser,'build','app.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libapp.a')
os.environ['APP_BINDINGS']=str(work/'abi/app.rs')
if bench:
    compile_rs(root/'oracle/bench.rs','bench',deps,'-L','.','-lstatic=app')
    print(run(2,'./bench'))
    sys.exit()
test='\npub fn test_vectors() -> bool:\n'
for i,line in enumerate(vectors.splitlines()):
    if i<2: test+='\tif not ('+line+'): return false\n'
    else: test+=f'\npub fn test_case_{i}() -> bool:\n\treturn '+line+'\n'
test=test.replace('\n\npub fn test_case_2()', '\n\treturn true\n\npub fn test_case_2()')
e['vectors']=len(vectors.splitlines())
if Path('oracle/test.lsrk').exists(): test+=Path('oracle/test.lsrk').read_text()
(work/'tests.lsrk').write_text(src+test)
run(2,laser,'test','tests.lsrk')
run(2,laser,'build','tests.lsrk','--release','--lean','--target=wasm32')
run(2,'node',root/'oracle/wasm.js')
for line in Path('oracle/mutations').read_text().splitlines():
    before,after=line.split('|')
    assert before in body
    (work/'mut.lsrk').write_text(base+'\n'+body.replace(before,after,1)+test)
    run(2,laser,'test','mut.lsrk',refuse=True)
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
    (depdir/dest).symlink_to(work/dest)
def units(module):
    text=(app/'src'/(module+'.rs')).read_text()
    (work/(module+'.inc')).write_text(text[text.index('#[cfg(test)]\nmod tests'):])
link=['-L','.','-lstatic=app']
mdfiles="offsets video unicode base block dest inline url segment style json atoms pieces reply wire values edit newline selection entry"
(work/'md.lsrk').write_text('\n'.join(Path('vendor/markdown/'+x+'.lsrk').read_text() for x in mdfiles.split()))
md=json.loads(run(1,laser,'build','md.lsrk','--release','--lean','--emit-abi','md','--static-lib','libmd.a','--json'))
e['markdown']=dict(approved=md['lean_approved'],residual=md['lean_total']-md['lean_approved'])
os.environ['MD_BINDINGS']=str(work/'md/md.rs')
link+=['-lstatic=md']
if name=='data':
    for m in ['map','lib','widget']: units(m)
    tests(adapter,['exact_data_seam'],*link)
    replace('caltrain_data',adapter,['exact_data_seam'],*link)
    app=app.parent
    os.environ['CARGO_MANIFEST_DIR']=str(app)
    deps='caltrain_data contract exact_core_engine exact_core_plan exact_data_seam exact_engine_api exact_engine_carrier exact_plan exact_scene'.split()
    replace('caltrain',app/'src/lib.rs',deps)
    tests(app/'tests/app.rs',deps+['caltrain'])
else:
    for a in artifacts:
        if a['reason']=='build-script-executed' and (Path(a['out_dir'])/'terminal_links.rs').exists() and pkg in a['package_id']:
            os.environ['OUT_DIR']=a['out_dir']
    deps=['exact_plan','exact_terminal','contract']
    if name=='vim':
        deps.append('exact_js_ibex_compile')
        units('buffer')
        tests(adapter,deps,*link)
    else:
        deps.append('exact_markdown')
    crate=pkg.replace('-','_')
    replace(crate,adapter,deps,*link)
    tests(next((app/'tests').glob('*.rs')),deps+[crate])
