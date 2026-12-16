import os, platform, subprocess, json, shlex, hashlib, sys, re
from pathlib import Path
root=Path.cwd()
work=Path(os.environ['TMPDIR'])
target=Path(os.environ['CARGO_TARGET_DIR'])
game=Path(os.environ['RUST_TREE'])/'game' if os.environ.get('RUST_TREE') else None
laser=os.environ['LASER']
report=dict(rust_pin=os.environ.get("EXACT3_PIN","fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"),
    compiler_pin=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
    compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),host=platform.platform())
def run(*args,cwd=work,reject=False,binary=False,record=None):
    cmd=shlex.join(list(map(str,args)))
    for x,y in [(laser,'$LASER'),(root,'$FX'),(work,'$TMPDIR'),(target,'$CARGO_TARGET_DIR'),(game,'$RUST_TREE/game')]:
        if x is not None: cmd=cmd.replace(str(x),y)
    if '--target=wasm32' in args:
        args=(*args,'--wasm-ld-arg','-zstack-size=1048576')
        cmd+=' --wasm-ld-arg -zstack-size=1048576'
    print(cmd[:140],flush=True,file=sys.stderr)
    (section if record is None else record).setdefault('commands',[]).append(cmd)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    if '--owner' in args and p.returncode==0:
        note=(p.stdout+p.stderr).decode()
        section[{'store':'owner_build','limited':'limited_build','row_limit':'row_limit_build'}[args[-1]]]=note.replace(str(work),'$TMPDIR').strip()
    if bool(p.returncode)!=reject:
        (work/"failure.log").write_bytes(p.stderr+p.stdout)
        print(p.stderr.decode()[-4000:],p.stdout[:2000].decode(errors='replace'))
        raise RuntimeError(cmd)
    return p.stdout if binary else p.stdout.decode()
def literal(data):
    return 'b"'+''.join('\\x%02x'%i for i in data)+'"'
def compile_rs(name,*extra):
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',
        *[a for p in sorted(deps) for a in ('-L',f'dependency={p}')],
        *[a for n in ('fx','math','core') for a in ('--extern',f'exact_game_{n}={libs[n]}')],
        root/f'oracle/{name}.rs',*extra,'-o',work/name,cwd=game)
section=report['rung1']={}
snapshots=sorted((root/'../../base/snapshot').glob('[0-9][0-9][0-9]'))
assert snapshots, 'missing base snapshots'
for file in sorted(Path('vendor/base').rglob('*.lsrk')):
    relative=file.relative_to('vendor/base')
    matches=[d.name for d in snapshots if (d/relative).is_file() and (d/relative).read_bytes()==file.read_bytes()]
    print(file, 'matches base', matches, file=sys.stderr,flush=True)
    assert snapshots[-1].name in matches, f'{file} differs from newest base {snapshots[-1].name}'
    section.setdefault('base',{})[str(relative)]=matches[-1]
for file in sorted(Path('vendor').rglob('*')):
    if not file.is_file(): continue
    relative=file.relative_to('vendor')
    section.setdefault('vendor_sha256',{})[str(relative)]=hashlib.sha256(file.read_bytes()).hexdigest()
    if relative.parts[0]=='base' or file.name=='SNAPSHOT': continue
    source=Path('..')/relative
    if str(relative) in ('math/expand.lsrk','math/mix.def','math/pose.def'):
        source=Path('../math/shaders')/file.name
    elif str(relative)=='core/sampling.def':
        source=Path('../core/motion')/file.name
    assert file.read_bytes()==source.read_bytes(),(file,source)
section['data_revision']=Path('vendor/data/SNAPSHOT').read_text().strip()
order=Path('order').read_text().splitlines()
from join import join
(work/'expand.lsrk').write_text(join(order[:order.index("part0.lsrk")], work))
run(laser,'build','expand.lsrk','--lean','--release','--target=wasm32','-o','expand.wasm')
run('node',root/'shaders/expand.mjs')
assert Path('definition.lsrk').read_bytes()==(work/'part3.lsrk').read_bytes()
def unique(text):
    names=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',text,re.M)
    assert len(set(names))==len(names),[n for n in set(names) if names.count(n)>1]
src=join(order, work)
unique(src)
from owner import build as build_store
build_store(run,laser,work,src)
(work/'fx.lsrk').write_text(src)
proof=json.loads(run(laser,'verify','fx.lsrk','--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
section.update(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
run(laser,'build','fx.lsrk','--lean','--release','--emit-abi','native')
run(laser,'build','fx.lsrk','--lean','--release','--target=wasm32','-o','fx.wasm')
run('node',root/'shaders/emit.mjs')
section['source_sha256']=hashlib.sha256(src.encode()).hexdigest()
if sys.argv[1:]==['build']: sys.exit()
if sys.argv[1:]==['reading']:
    # Other exports in the vendored data module include the C keyword signed.
    api=(work/'native/fx.h').read_text()
    exports=re.findall(r'^uint32_t laser_fx_(?:digest|frame_report)\(.*?;',api,re.M)
    assert len(exports)==2
    (work/'native/reading.h').write_text('\n'.join(exports)+'\n')
    run('clang','-std=c11','-ffp-contract=off','-O3','-Inative',root/'examples/reading.c',
        'native/fx.c','-lm','-o','example')
    output=run('./example')
    wasm=run('node',root/'oracle/reading.mjs')
    assert output.splitlines()[0]=='digest '+wasm.splitlines()[0]
    print(output,end='')
    sys.exit()
from owner import probe
probe(run,root,work,laser)
section['owner_probes']=sum(cmd.startswith(('./owner_test','./limited_test')) for cmd in section['commands'])
if sys.argv[1:]==['integration']:
    from integrate import integrated
    section=report['rung3']={}
    integrated(run,root,game,work,section)
    sys.exit()
section=report['rung2']={}
report['rustc']=run('rustc','--version',cwd=game).strip()
h=hashlib.sha256()
for path in sorted((game/'fx').rglob('*.rs')):
    h.update(str(path.relative_to(game)).encode()+b'\0'+path.read_bytes())
report['reference_fx_sha256']=h.hexdigest()
if not sys.argv[1:] and not os.getenv('FX_SERIAL'):
    from integrate import integrated
    from concurrent.futures import ThreadPoolExecutor
    from functools import partial
    pool=ThreadPoolExecutor(max_workers=1)
    r3=report['rung3']={}
    future=pool.submit(integrated,partial(run,record=r3),root,game,work,r3)
messages=run('cargo','build','--message-format=json','--offline','--locked','--release','-p','exact-game-fx','-p','exact-game-core','-p','exact-game-math',cwd=game)
deps=set()
libs={}
for msg in map(json.loads,messages.splitlines()):
    if msg['reason']!='compiler-artifact': continue
    for filename in msg['filenames']:
        path=Path(filename)
        if path.suffix in ('.rlib','.so','.dylib'): deps.add(path.parent)
        if path.suffix=='.rlib' and msg['target']['name'].startswith('exact_game_'):
            libs[msg['target']['name'][11:]]=path
common=(game/'fx/tests/common/mod.rs').read_text().split('pub fn validate_shader')[0]
(work/'common.rs').write_text(common.split('\n',1)[1].replace('../',str(game/'fx/tests')+'/'))
if sys.argv[1:]==['bench']:
    run('clang','-std=c11','-ffp-contract=off','-O3','-c','native/fx.c','-o','fx.o')
    compile_rs('bench','-C',f'link-arg={work}/fx.o')
    print(run('python3',root/'oracle/paired.py'),end='')
    sys.exit()
(work/'corpus.rs').write_text(f'#[path="{game}/fx/tests/corpus/mod.rs"] mod corpus;')
compile_rs('vectors')
data=run('./vectors',binary=True)
section.update(division=len(data)//24,sha256=hashlib.sha256(data).hexdigest())
tests='\nconst FX_DIV: Slice[u8]='+literal(data)+'\n' 
for name,width in [('seed',40),('density',12),('rounding',8),('ties',8),('motion',32),('draw',92),('compact',0),('content',56),('history',96),('wide',28),('regions',16),('particle',380),('boundary',704),('admission',436),('sort_edges',884)]:
    v=(work/(name+'.bin')).read_bytes()
    tests+=f'const FX_{name.upper()}: Slice[u8]='+literal(v)+'\n'
    if width:
        assert len(v)%width==0
        section[name]=len(v)//width
    else:
        pos=count=0
        while pos<len(v):
            pos+=259+v[pos]
            count+=1
        assert pos==len(v) and count
        section[name]=count
    section.setdefault('vector_sha256',{})[name]=hashlib.sha256(v).hexdigest()
tests+=Path('oracle/replay.lsrk').read_text()+Path('oracle/content.lsrk').read_text()+Path('oracle/state.lsrk').read_text()+Path('oracle/boundary.lsrk').read_text()
for name in ['definition','full','local','vertex','picture']:
    file=(work/(name+'.wgsl')) if name not in ('vertex','picture') else Path('shaders',name)
    assert file.read_bytes()==(work/(name+'.rust')).read_bytes(),name
    section[name+'_bytes']=file.stat().st_size
def replay(source,bad=False):
    (work/'test.lsrk').write_text(source+tests)
    verdict=json.loads(run(laser,'test','test.lsrk','--json',reject=bad))
    if bad: return verdict['failed']>0
    else:
        assert verdict['ok'] and verdict['passed'] and len(verdict['arms'])==3
        assert verdict['test_report_version']==2 and verdict['entry_errors']==0
        entry,=verdict['entries']
        assert entry['path']=='test.lsrk' and entry['status']=='complete'
        assert len(entry['tests'])==verdict['passed'] and all(t['status']=='passed' for t in entry['tests'])
        section.update(tests=verdict['passed'],arms=verdict['arms'],native_tests=[t['name'] for t in entry['tests']])
run('clang','-std=c11','-ffp-contract=off','-O3','-c','native/fx.c','-o','fx.o')
compile_rs('float_edges','-C',f'link-arg={work}/fx.o','-C',f'link-arg={work}/owner_probe.o')
accepted,refused,reach,looks=map(int,run('./float_edges').split())
assert min(accepted,refused,reach,looks)>0
section['float_edges']=dict(accepted=accepted,refused=refused,reach_axes=reach,looks=looks)
compile_rs('declarations','-C',f'link-arg={work}/fx.o')
words,payload,axes=map(int,run('./declarations').split())
assert (words,payload,axes)==(7,192,3)
section['constant_declarations']=dict(metadata_words=words,payload_bytes=payload,reach_axes=axes)
compile_rs('sort','-C',f'link-arg={work}/fx.o')
section['sorted_permutations']=int(run('./sort'))
assert section['sorted_permutations']>0
compile_rs('audit','-C',f'link-arg={work}/fx.o')
section['case_mappings']=int(run('./audit'))
assert section['case_mappings']>0
compile_rs('reading','-C',f'link-arg={work}/fx.o')
values=run('./reading')
assert run('node',root/'oracle/reading.mjs')==values
section['reading_native_wasm']=values.splitlines()
from source import source_tests
tests+=source_tests(work,literal,values)
gold=Path('oracle/vectors')
assert data==(gold/'div.bin').read_bytes() and values==(gold/'values.txt').read_text()
for f in gold.iterdir():
    if f.name not in ('div.bin','values.txt'): assert (work/f.name).read_bytes()==f.read_bytes(),f.name
for f in sorted(Path('oracle').glob('probe*.lsrk')):
    tests+='\n'+f.read_text()
unique(src+tests)
replay(src)
names=re.findall(r'pub fn (test_fx_\w+)\(',tests)
(work/'mut.lsrk').write_text(src+tests.replace('pub fn test_fx_','@export_abi\npub fn test_fx_'))
run(laser,'build','mut.lsrk','--lean','--release','--target=wasm32','-o','mut.wasm')
answers=run('node',root/'oracle/mutate.mjs',*names).splitlines()
assert answers==['true']*len(names),list(zip(names,answers))
assert sorted(names)==sorted(section['native_tests'])
section['wasm']=names
print('validated',names,values,flush=True)
if sys.argv[1:]==['dev']: sys.exit()
from mutate import run_all
run_all(run,laser,root,work,src+tests,section)
if os.getenv('FX_SERIAL'):
    from integrate import integrated
    section=report['rung3']={}
    integrated(run,root,game,work,section)
else:
    future.result()
    pool.shutdown()
assert report['compiler_sha256']==hashlib.sha256(Path(laser).read_bytes()).hexdigest()
(work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print('Evidence written to',work/'evidence.json')
