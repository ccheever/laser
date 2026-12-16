"""Build only in a private directory. Keep the pin, commands and counts together."""
from pathlib import Path
import csv, collections, hashlib, json, os, platform, random, re, shutil, statistics, struct, subprocess, sys

root=Path.cwd()
oracle=root/'oracle'
work=Path(os.environ['TMPDIR'])
target=Path(os.environ['CARGO_TARGET_DIR'])
if 'RUST_TREE' in os.environ:
    tree=Path(os.environ['RUST_TREE']).resolve()
    game=tree/'game'
    crate=game/'2d'
laser=os.environ['LASER']
mode=sys.argv[1]
assert mode in ('check','build','bench','quick','mutant','pack')
commands=[]
pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
assert re.fullmatch('[0-9a-f]{40}',pin),pin
stack=['--wasm-ld-arg','-zstack-size=1048576']
evidence=dict(compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
              lean_checker_sha256=hashlib.sha256(Path(os.environ['LASER_LEAN_CHECK']).read_bytes()).hexdigest(),
              rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
              exact3=os.environ['EXACT3_PIN'],
              compiler=pin,
              host=platform.platform(),commands=commands,rungs={})
def run(*args,cwd=work,negative=False):
    cmd=list(map(str,args))
    p=subprocess.run(cmd,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    short=' '.join(cmd)
    paths=[(laser,'$LASER'),(work,'$work'),(target,'$CARGO_TARGET_DIR'),(root,'$crate')]
    if 'RUST_TREE' in os.environ: paths.append((tree,'$RUST_TREE'))
    for original,new in paths:
        short=short.replace(str(original),new)
    if cmd[-1]=='--version' and Path(cmd[0]).name=='bun': short='bun --version'
    log='log'+str(len(commands))
    (work/log).write_text(p.stdout)
    commands.append(dict(command=short,exit=p.returncode,log=log))
    if negative:
        if p.returncode and 'FAIL test_g2_' in p.stdout and '3-arm parity' in p.stdout: return p.stdout
    elif not p.returncode: return p.stdout
    raise SystemExit(short+'\n'+p.stdout[-2400:])

names=(root/'modules').read_text().split()
def join(paths):
    return '\n'.join(p.read_text() for p in paths)
# Retain the unedited provider. Include just the UTF-8 functions in the join.
snapshots=root.parents[1]/'base/snapshot'
evidence['base']={}
for path in sorted((root/'vendor/base').rglob('*.lsrk')):
    data=path.read_bytes()
    if mode=='mutant' and not snapshots.is_dir():
        # kmutate copies only this crate. Preserve the published digest there.
        assert path.name=='text.lsrk' and hashlib.sha256(data).hexdigest()=='dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866'
        continue
    versions=sorted(s for s in snapshots.iterdir() if s.is_dir() and s.name.isdigit())
    matching=[s.name for s in versions if (s/path.name).is_file() and (s/path.name).read_bytes()==data]
    print('Base',path.name,'matches',matching,flush=True)
    assert matching and versions[-1].name in matching,path
    evidence['base'][str(path.relative_to(root))]=matching
base=(root/'vendor/base/006/text.lsrk').read_text()
utf8=base[base.index('pub fn base_scalar'):base.index('// Case data')]
math=(root/'vendor/game/math/scalar.lsrk').read_text()
scalar=math[:math.index('fn gm_signed')]+math[math.index('pub fn gm_sqrt'):math.index('// Round the magnitude')]
from providers import dependencies
src=utf8+scalar+dependencies(root)+join([root/(m+'.lsrk') for m in names])
def audit(program):
    names=re.findall(r'^(?:pub )?(?:fn|const|owner|record|sum) (\w+)',program,re.M)
    duplicates=[n for n,c in collections.Counter(names).items() if c>1]
    assert not duplicates,duplicates
    return len(names)
evidence['unique_declarations']=audit(src)
(work/'g2.lsrk').write_text(src)
def build():
    out=run(laser,'build','g2.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libg2.a')
    a,t=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved',out).groups())
    evidence['rungs'][1]=dict(approved=a,residual=t-a,functions=src.count('fn g2_'),source_sha256=hashlib.sha256(src.encode()).hexdigest())
    print(evidence['rungs'][1],flush=True)
    run(laser,'build','g2.lsrk','--lean','--release','--target=wasm32')
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','g2_native',
        'abi/g2.rs','-Lnative=.','-lstatic=g2','-o','libg2_native.rlib')

def harvest():
    os.environ['CARGO_PKG_NAME']='exact-game-2d'
    report=run('cargo','build','--offline','--locked','--release','--message-format=json','-p','exact-game-2d',cwd=game)
    libs={}
    for r in report.splitlines():
        if r.startswith('{'):
            entry=json.loads(r)
            for p in entry.get('filenames',[]):
                if p.endswith(('.rlib','.dylib','.so')): libs[entry['target']['name']]=p
    flags=['-Ldependency='+d for d in sorted({str(Path(p).parent) for p in libs.values()})]
    for lib in ('exact_game_2d','exact_game_core','exact_game_asset','exact_game_render_core','exact_game_math','exact_game_fx'):
        flags+=['--extern',lib+'='+libs[lib]]
    fixtures='\n'.join(f.read_text() for f in (crate/'tests').rglob('*.rs'))
    keys=sorted({int(s) for s in re.findall(r'Order::Key\(([-\d_]+)\)',fixtures)})
    fixes=(crate/'tests/fixes.rs').read_text()
    key=re.search(r'\d[\d_]+ - i as i64',fixes)[0]
    y=re.search(r'\d+\. \+ i as f32 \* 0.5',fixes)[0]
    modules=f'fn fixture(i:u32)->(i64,f32){{({key},{y})}}\nfn fixture_keys()->Vec<u32>{{vec!{keys}.into_iter().map(|x:i32|x as u32).collect()}}\n'
    text=(crate/'tests/text.rs').read_text()
    modules+=text[text.index('fn custom_set('):text.index('#[test]\nfn glyph_set_validation')]
    invalid=text.split('fn glyph_set_validation_names_each_fix()')[1].split('for (set, sentence)')[0].split('= vec!')[1]
    modules+="fn invalid_sets()->Vec<(GlyphSet,&'static str)>{vec!"+invalid.split('];')[0]+"]}\n"+(oracle/'prepare.rs').read_text()
    fields=(crate/'tests/fields/mod.rs').read_text().split('fn shape_kind_fields_determine_geometry()')[1]
    modules+='fn fields_fixture()->[ShapeKind;6] { '+fields.split('for kind in ')[1].split('] {')[0]+'] }\n'
    pending=(crate/'tests/unit/particle_pending.rs').read_text()
    counts=re.search(r'for count in (\[[0-9, ]+\])',pending)[1]
    modules+=f'fn pending_counts()->[usize;2]{{{counts}}}\n'
    inventory=(crate/'tests/inventory.rs').read_text()
    modules+='use exact_game_core::math;\n'+inventory[inventory.index('fn sample('):inventory.index('#[derive')]
    from physics import fragments, record_fragments, clip_fragments, generation_fragments, example_fragments, hud_fragments
    late=(crate/'src/late.rs').read_text()
    replacement=late[late.index('// Freed holes'):late.index('\n    }\n    fn sync(&self, pictures')]
    modules+=(oracle/'wait.rs').read_text().replace('// pinned replace',replacement)
    modules+=fragments(crate)+(oracle/'physics.rs').read_text()
    modules+=record_fragments(crate)+(oracle/"records.rs").read_text()
    registration=(crate/'src/lib.rs').read_text().split('    fn register_shared<',1)[1]
    def fragment(start,stop):
        i=registration.index(start)
        return registration[i:registration.index(stop,i)]
    probe=(oracle/'registration.rs').read_text()
    probe=probe.replace('// POSE_BRANCH', fragment('if self.fault(Fault2d::FullResort)', 'let mut parts = shader::Parts'))
    probe=probe.replace('// SAMPLER_BRANCH', fragment('r.sampler(', 'let layout = [VertexFormat'))
    modules+=probe.replace('// QUAD_BYTES', fragment('let mut quad = Vec::with_capacity', 'let quad = r.geometry'))
    modules+=clip_fragments(crate)+(oracle/"clips.rs").read_text()
    modules+=generation_fragments(crate,oracle)
    modules+=example_fragments(crate)
    from physics import projection_fragments,particle_quad_fragments
    modules+=projection_fragments(crate)+particle_quad_fragments(crate)
    shutil.copytree(crate/'src',work/'src')
    with (work/'src/layers.rs').open('a') as f:
        f.write('\n'+(oracle/'layers.rs').read_text())
    # Rust Seen and Posed have private constructors. Preserve method bodies
    # and substitute borrowed projections with the same field types.
    r=(crate/'src/report.rs').read_text()
    probe=r[r.index('pub fn describe('):r.index('/// Aggregate report')]
    probe+=r[r.index('pub fn describe_text('):r.index('/// Digest of representative')]
    probe+=r[r.index('pub(crate) fn local_bounds'):r.index('pub(super) fn place<')]
    probe=probe.replace('&Seen',"&FrameRead<'_>").replace("&exact_game_render_core::Posed<'_>","&FrameRead<'_>")
    probe=probe.replace('fn describe(', 'fn read_description(').replace('fn describe_text(', 'fn read_text(').replace('fn local_bounds<','fn read_bounds<')
    with (work/'src/report.rs').open('a') as f:
        f.write('\n'+probe+(oracle/'report.rs').read_text())
    from install.probes import append
    append(work,crate)
    with (work/'src/hud.rs').open('a') as hud:
        hud.write('\n'+(oracle/'hud.rs').read_text()+hud_fragments(crate))
    with (work/'src/lib.rs').open('a') as f:
        f.write('\ninclude!("../reference.rs");\n')
    (work/'modules.rs').write_text(modules+'\n')
    for file in ['reference.rs','bench.rs']: shutil.copy(oracle/file,work)
    from generated import append as generators
    generators(oracle,work,hud_fragments(crate))
    flags+=['--extern','k='+str(work/'libg2_native.rlib')]
    if mode=='bench': flags+=['--cfg','benchmark']
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','-C','codegen-units=1',*flags,work/'src/lib.rs','-o',work/'reference',cwd=game)
    if mode=='bench': return run('./reference')
    from atlas_profiles import compare as atlas_compare
    evidence['atlas_profiles']=atlas_compare(run,work,crate,flags)
    total,accepted,reports,pixels=map(int,run('./reference','generated').split())
    assert total>=1000000 and 0<accepted<total and reports>=1000000 and pixels>=1000000
    evidence['generated']=dict(text=total,accepted=accepted,reports=reports,pixels=pixels)
    from delivery import delivery
    extra,delivery_stats=delivery(run,work,crate,flags)
    for profile,r in evidence['atlas_profiles'].items():
        match=re.fullmatch(r'E0200\(4294967295,4294967295,(\d+),0\)',r['overflow'])
        count=int(match[1]) if match else 0
        extra+=f"atlasoverflow {int(profile!='release')} {200 if match else 2} {count&0xffffffff} {count>>32}\n"
    run('rustc','--edition=2021','-O','--extern','k=libg2_native.rlib',oracle/'floats.rs','-o','floats')
    count=int(run('./floats'))
    assert count>0
    evidence['delivery']=dict(delivery_stats,floats=count)
    lib=(crate/'src/lib.rs').read_text()
    i=lib.index('pub enum LayerDepthSeed')
    (work/'depth.rs').write_text(lib[i:lib.index('}',i)+1])
    pictures=(crate/'src/pictures.rs').read_text()
    debug=pictures[pictures.index('pub(crate) fn pending_particle()'):pictures.index('pub(crate) fn resolve_pending(')]
    (work/'shader.rs').write_text(debug+(oracle/'shader.rs').read_text())
    run('rustc','--edition=2021','-C','debug-assertions=yes',*flags,'shader.rs','-o','shader')
    debug_row,shaders=run('./shader').split('\n',1)
    assert debug_row.startswith('placeholder_debug ')
    extra+=debug_row+'\n'
    (work/'shaders').write_text(shaders)
    run('rustc','--edition=2021','--extern','k=libg2_native.rlib',oracle/'shader_bytes.rs','-o','shader_bytes')
    run('./shader_bytes')
    evidence['shader_byte_comparisons']=len(shaders.splitlines())
    result=run('./reference')
    variants={key:int((work/(key+'-count')).read_text()) for key in ('layer','particle')}
    assert variants==dict(layer=160,particle=6),variants
    evidence['shader_extensions']=variants
    return result+extra+shaders

checks=join(sorted(oracle.glob('*.lsrk'))+[oracle/'install/check.lsrk'])
def replay(vectors,supplement=False):
    rows=collections.defaultdict(list)
    for line in vectors.splitlines():
        label,*words=line.split()
        rows[label].append(b''.join(struct.pack('<I',int(w)) for w in words))
    tests={}
    for label,values in rows.items():
        cases=[]
        for i,bs in enumerate(values):
            if i%16==0: cases.append(f'\n@export_abi\npub fn test_g2_{label}_{i}() -> bool:\n')
            data=''.join(f'\\x{b:02x}' for b in bs)
            cases.append(f'\tif not g2_check_{label}(b"{data}"): return false\n')
            if i%16==15 or i+1==len(values): cases.append('\treturn true\n')
        tests[label]=''.join(cases)
    suite=checks+''.join(tests.values())
    audit(src+suite)
    if supplement:
        (work/'main-tests.lsrk').write_bytes((work/'tests.lsrk').read_bytes())
        (work/'main-tests.wasm').write_bytes((work/'tests.wasm').read_bytes())
    (work/'tests.lsrk').write_text(src+suite)
    if mode=='pack':
        from pack import prepare
        prepare(root,work,names,src+suite,stack)
        return
    if mode=='mutant':
        from focus import focus
        subset,expected=focus((root/os.environ['G2_MODULE']).read_text(),src+suite)
        (work/'tests.lsrk').write_text(subset)
        run(laser,'build','tests.lsrk','--lean','--release','--target=wasm32',*stack)
        count=int(run('node',oracle/'wasm.mjs'))
        assert count==expected>0
        return
    report=json.loads(run(laser,'test','tests.lsrk','--json','--native-timeout-ms','3600000'))
    assert report['test_report_version']==2 and report['ok'] and not report['entry_errors']
    entry,=report['entries']
    assert entry['path']=='tests.lsrk' and entry['status']=='complete'
    found=[t['name'] for t in entry['tests']]
    expected=re.findall(r'^(?:pub )?fn (test_\w+)\(',src+suite,re.M)
    assert sorted(found)==sorted(expected) and all(t['status']=='passed' for t in entry['tests'])
    passed=report['passed']
    assert passed==len(found)>0 and not report['failed']
    assert report['arms']==['native-o3','native-asan-ubsan','pilot']
    print('Three-arm tests passed',passed,flush=True)
    run(laser,'build','tests.lsrk','--lean','--target=wasm32','--release',*stack)
    assert int(run('node',oracle/'wasm.mjs'))==passed
    if supplement:
        evidence['captured']=dict(tests=passed,wasm=passed,vectors=len(rows['captured']))
        (work/'captured.txt').write_text(vectors)
        return
    (work/'vectors.txt').write_text(vectors)
    if mode=='quick': return
    from mutate import mutants,colour_overflow
    evidence['offset_control']=colour_overflow(run,work,laser,src)
    killed=mutants(run,work,laser,src,checks,tests)
    evidence['rungs'][2]=dict(tests=passed,wasm=passed,vectors={k:len(v) for k,v in rows.items()},refused=killed)

def bench(samples):
    print(samples)
    (work/'paired.csv').write_text(samples)
    rows=[list(map(int,l.split(','))) for l in samples.splitlines()[1:]]
    for n in (3,4):
        ratios=[100*(r[n]/r[2]-1) for r in rows]
        rng=random.Random(2031)
        boot=sorted(statistics.median(rng.choices(ratios,k=len(rows))) for _ in range(5000))
        print(n,statistics.median(ratios),boot[125],boot[4875])

if mode in ('mutant','pack'):
    replay((oracle/'vectors.txt').read_text()+(oracle/'captured.txt').read_text())
    sys.exit()
if mode=='check':
    if sys.platform=='darwin' and shutil.which('ld64.lld'):
        evidence['lld_on_path']=run('ld64.lld','--version').strip()
    shutil.copytree(oracle/'adapter',work/'adapter')
    sys.path.insert(0,str(work))
build()
if mode=='build': sys.exit()
with (root/'coverage.csv').open() as f:
    rows=list(csv.DictReader(f))
assert len(rows)==len({r['rust_path'] for r in rows})>0
rust_files={str(p.relative_to(tree)) for p in crate.rglob('*.rs')}
assert rust_files=={r['rust_path'] for r in rows}
inputs=hashlib.sha256()
for r in rows:
    data=(tree/r['rust_path']).read_bytes()
    assert data.count(b'\n')==int(r['rust_lines']),r['rust_path']
    inputs.update(data)
evidence['rust_inputs']={'files':len(rows),'lines':sum(int(r['rust_lines']) for r in rows),'sha256':inputs.hexdigest()}
results=harvest()
if mode=='bench':
    bench(results)
    sys.exit()
replay(results)
if mode=='check':
    from extrema import compare
    evidence["extrema"]=compare(run,work,crate)
    from adapter.overlay import integrate
    evidence['rungs'][3]=integrate(run,work,target,tree)
    from adapter.trace import audit as audit_trace
    integrated=evidence['rungs'][3]
    integrated['runtime']=audit_trace(work,root,rows,integrated,evidence['delivery'])
    replay(run('./reference'),True)
    # Repeat the large-frame reproducer with the entire vector corpus at -O0.
    primary=(work/'main-tests.lsrk').read_text()
    secondary=(work/'tests.lsrk').read_text()
    assert secondary.startswith(src+checks)
    both=primary+secondary[len(src+checks):]
    audit(both)
    (work/'tests.lsrk').write_text(both)
    run(laser,'build','tests.lsrk','--lean','--target=wasm32',*stack)
    count=int(run('node',oracle/'wasm.mjs'))
    assert count==both.count('pub fn test_g2_')>0
    evidence['unoptimized_wasm']=dict(tests=count,stack_bytes=1048576)
    shutil.copy(oracle/'mutations.tsv',work)
    evidence['files']={filename:hashlib.sha256((work/filename).read_bytes()).hexdigest()
                       for filename in ('vectors.txt','captured.txt','visits.tsv','sites.tsv','mutations.tsv')}
    for key,exe in [('compiler_sha256',laser),('lean_checker_sha256',os.environ['LASER_LEAN_CHECK'])]:
        assert evidence[key]==hashlib.sha256(Path(exe).read_bytes()).hexdigest(),f'{key} changed during check'
    (work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
