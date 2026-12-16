from pathlib import Path
import projection, dispatch, jobs, verify, prelayout, session, features, assembly, staging
import hashlib, json, os, platform, re, subprocess, sys, tempfile

env = os.environ
here = Path.cwd()
work = Path(env['TMPDIR']).resolve()
native = dict(env)
if 'AT_SDKROOT' in native:
    native['SDKROOT'] = native['AT_SDKROOT']
laser = env['LASER']
mode = sys.argv[1:]
if mode == ['replay']:
    temp = tempfile.TemporaryDirectory(dir=work)
    work = Path(temp.name)

def run(args, cwd=work, environment=env, fail=False):
    p = subprocess.run(args, cwd=cwd, env=environment, capture_output=True, text=True)
    if (p.returncode != 0) != fail:
        raise RuntimeError(str(args) + '\n' + p.stdout[-1800:] + p.stderr[-2400:])
    return p.stdout

def source():
    return projection.world()+'\n'.join(Path(f).read_text() for f in Path('order').read_text().splitlines()) + '\n'

def lit(data):
    return 'b"' + ''.join(chr(x) if 32 <= x < 127 and x not in (34,92) else f'\\x{x:02x}' for x in data) + '"'

def paths(rows):
    tests = Path('oracle/paths.lsrk').read_text()
    for i, row in enumerate(rows):
        name, names, path, result, present = row.split('\t')
        args = [lit(bytes.fromhex(x)) for x in (name,names,path,result)]
        tests += f"""
pub fn test_at_products_directory_{i}() -> bool:
	facets no_gc, fuel
	return at_products_directory_case(name: {args[0]}, names: {args[1]}, path: {args[2]}, present: {str(bool(int(present))).lower()}, expected: {args[3]})
"""
    return tests

def build(program, wasm=False):
    file = 'portable' if wasm else 'products'
    (work/(file+'.lsrk')).write_text(program)
    args = ['build', file+'.lsrk', '--lean', '--release']
    if wasm:
        args += ['--target=wasm32','--wasm-ld-arg=-zstack-size=2097152','-o','products.wasm']
    else:
        args += ['--static-lib','libproducts.a','--emit-abi','abi']
    p = subprocess.run([laser,*args], cwd=work, env=native, capture_output=True, text=True)
    log = p.stdout + p.stderr
    if p.returncode: raise RuntimeError(log[-1800:])
    match = re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',log)
    a,b = [int(n) for n in match.groups() if n]
    return dict(command='laser '+' '.join(args),approved=a,residual=b-a)

def test(program, n, fail=False):
    (work/'replay.lsrk').write_text(program)
    result = json.loads(run([laser,'test','replay.lsrk','--json'],environment=native,fail=fail))
    if result.get('test_report_version')!=2 or result['entry_errors'] or len(result['entries'])!=1 or result['entries'][0]['status']!='complete':
        raise ValueError(str(result)[:1200])
    if fail:
        if result['ok'] or not result['failed']: raise ValueError('mutation survived')
        return result['failed']
    assert Path(result['entries'][0]['path']).name=='replay.lsrk'
    if not result['ok'] or result['passed']!=n: raise ValueError(str(result)[:1200])
    print(n,'three-arm tests passed',flush=True)

def harvest():
    tree = Path(env['RUST_TREE']).resolve()
    cmd = ['cargo','build','--offline','--locked','-p','exact-apple-tool','--lib','--message-format=json']
    libs = {}
    deps = set()
    for line in run(cmd,tree).splitlines():
        row = json.loads(line)
        for path in row.get('filenames',[]):
            if path.endswith(('.rlib','.dylib','.so','.a')): deps.add(Path(path).parent)
            if path.endswith('.rlib'): libs[row['target']['name']] = Path(path)
    tool = libs['exact_apple_tool']
    run(['rustc','--edition=2021',here/'oracle/paths.rs',*[f'-Ldependency={d}' for d in sorted(deps)],
         '--extern',f'exact_apple_tool={tool}','-o','paths'])
    session_raw=session.harvest(tree,work,run)
    if mode==['harvest']: Path('oracle/session.tsv').write_text(session_raw)
    elif session_raw!=Path('oracle/session.tsv').read_text(): raise ValueError('session oracle changed')
    jobs_raw=jobs.harvest(tree,work,run)
    if mode==['harvest']: Path('oracle/jobs.tsv').write_text(jobs_raw)
    elif jobs_raw!=Path('oracle/jobs.tsv').read_text(): raise ValueError('build oracle changed')
    lattice=features.harvest(tree,work,run)
    if mode==['harvest']: Path('oracle/features.tsv').write_text(lattice)
    elif lattice!=Path('oracle/features.tsv').read_text(): raise ValueError('feature lattice oracle changed')
    steps=assembly.harvest(tree,work,run)
    if mode==['harvest']: Path('oracle/assembly.tsv').write_text(steps)
    elif steps!=Path('oracle/assembly.tsv').read_text(): raise ValueError('assembly oracle changed')
    staged=staging.harvest(tree,work,run)
    if mode==['harvest']: Path('oracle/staging.tsv').write_text(staged)
    elif staged!=Path('oracle/staging.tsv').read_text(): raise ValueError('staging oracle changed')
    entries=dispatch.harvest(run,here)
    if mode==['harvest']: Path('oracle/entries.tsv').write_text(entries)
    elif entries!=Path('oracle/entries.tsv').read_text(): raise ValueError('entry oracle changed')
    vectors = run(['./paths'])
    if mode == ['harvest']:
        Path('oracle/paths.tsv').write_text(vectors)
    elif vectors!=Path('oracle/paths.tsv').read_text():
        raise ValueError('unmodified crate path answers differ')
    return libs['serde_json'],deps,[' '.join(cmd),'rustc --edition=2021 session.rs && ./session','rustc --edition=2021 --cfg test jobs.rs && ./jobs <fixture names>','rustc --edition=2021 -O features.rs && ./features '+str(features.CASES)+' <apps>','rustc --edition=2021 -O assembly.rs && ./assembly '+str(assembly.CASES)+' <apps>','rustc --edition=2021 -O staging.rs && ./staging '+str(staging.CASES)+' <apps>','rustc --edition=2021 oracle/paths.rs with exact_apple_tool','./paths','rustc --edition=2021 oracle/entries.rs && ./entries <entry> <flags> <answer> <name>']

def mutants():
    from sweep import inputs
    errors={}
    seeds={
        'session.lsrk':[('if styled: need+=7','if styled: need+=6'),('if exclusions[i]!=0','if exclusions[i]==0')],
        'inputs.lsrk':[('if j[5]!=0','if j[5]==0')],
        'build.lsrk':[('if action==5','if action==4'),('or own==3','or own==2'),('if file==2','if file==1')],
        'fixtures.lsrk':[('flags=flags|8192','flags=flags|4096')],
        'identity.lsrk':[('if action==7:', 'if action==6:'),('b"-origin"','b"-origim"'),('if identifier and resident:', 'if identifier or resident:')],
        'features.lsrk':[('or (core and images)','or (core or images)'),('if (refusal&1)!=0 and q.status==0: q.status=3','if (refusal&1)!=0 and q.status==0: q.status=2'),('i: 54, on: every_row','i: 53, on: every_row')],
        'assembly.lsrk':[('and not hover and not visual_effects','and not visual_effects'),('if suffix==2:','if suffix==1:'),('if (fixtures&16)!=0:','if (fixtures&8)!=0:'),('at_registry=q.pos\n\t\trouter','router')],
        'staging.lsrk':[('if haptic_commands:\n\t\t\tvar prefix','if press:\n\t\t\tvar prefix'),('launch_marks=development and launch_transport','launch_marks=launch_transport'),('on: simulator and navigation and not resident)','on: simulator and navigation)'),('if worker: carrier=1','if worker: carrier=2')],
        'directory.lsrk':[('present and not','present and'),('if need>','if need>='),('name[0]==47','name[0]!=47')],
        'entries.lsrk':[('return not present or','return not present and'),('action: 8,','action: 1,'),('if linked:', 'if not linked:'),('if failed: return 2','if failed: return 0'),('if (request&1024)!=0','if (request&1024)==0')],
    }
    for file,pairs in seeds.items():
        files,tests=inputs(file)
        program='\n'.join(Path(f).read_text() for f in files)
        for before,after in pairs:
            if program.count(before)!=1: raise ValueError(before)
            errors[file+' '+before]=test(program.replace(before,after)+'\n'+tests,tests.count('pub fn test_at_products_'),True)
    return errors

def main():
    src=source()
    if mode==['bench']:
        from bench import bench
        return bench(src,build,run,work)
    if mode!=['replay']:
        snap=max(Path('../../../base/snapshot').glob('[0-9]*'))
        for path in list(Path('vendor/base').rglob('*.lsrk'))+[f for f in projection.dependencies() if 'base' in f.parts]:
            if path.read_bytes()!=(snap/path.name).read_bytes(): raise ValueError('update '+str(path))
        print('base text matches',snap.name,flush=True)
        serde,deps,commands=harvest()
        if mode==['harvest']: return
    rows=Path('oracle/paths.tsv').read_text().splitlines()
    tests=paths(rows)+dispatch.tests(lit)
    for file in ['build.lsrk','fixtures.lsrk','identity.lsrk','inputs.lsrk','session.lsrk']:
        tests+=jobs.replay(file,lit)[1]
    tests+=projection.tests(lit)
    tests+=features.tests(lit)
    tests+=assembly.tests(lit)
    tests+=staging.tests(lit)
    n=tests.count('pub fn test_at_products_')
    if mode==['replay']:
        test(src+tests,n)
        return
    library=build(src)
    fixed=projection.compile_driver(Path(env['RUST_TREE']),work,run,serde,deps)
    assert fixed==Path('oracle/manifest.tsv').read_text(),'manifest oracle changed'
    generated=projection.generated(run,1_000_000)
    test(src+tests,n)
    wasm=build(src+tests.replace('pub fn test_', '@export_abi\npub fn test_'),True)
    print(run(['node',here/'oracle/wasm.js','products.wasm',str(n)]))
    faults=mutants()
    from collections import Counter
    jobs_counts=Counter(s.split('\t')[0] for s in Path('oracle/jobs.tsv').read_text().splitlines())
    from adapter import integrate, providers, probe
    linked_source=providers.source(src)
    linked_library=build(linked_source)
    linked_library['sha256']=hashlib.sha256(linked_source.encode()).hexdigest()
    results=integrate.run(work)
    controls=probe.probe(work,env['RUST_TREE'])
    from adapter.controls import build_probe
    controls['build']=build_probe(work,env['RUST_TREE'])
    device=prelayout.compile_pair(work,Path(env['RUST_TREE']),run)
    surveys=verify.audit()
    evidence=dict(compiler_pin=env['K_PIN'],rust_pin=env['EXACT3_PIN'],rustc=run(['rustc','--version']).strip(),
        host=platform.platform(),source_sha256=hashlib.sha256(src.encode()).hexdigest(),
        rung1=[library,wasm],rung2=dict(commands=commands+['laser test replay.lsrk --json','node oracle/wasm.js products.wasm '+str(n)],
        surveys=surveys,generated=generated,manifest_vectors=len(fixed.splitlines()),feature_vectors=len(Path('oracle/features.tsv').read_text().splitlines()),assembly_vectors=len(Path('oracle/assembly.tsv').read_text().splitlines()),staging_vectors=len(Path('oracle/staging.tsv').read_text().splitlines()),build_vectors=jobs_counts,session_vectors=len(Path('oracle/session.tsv').read_text().splitlines()),dispatch_vectors=len(Path('oracle/entries.tsv').read_text().splitlines()),directory_vectors=len(rows),passed_per_arm=n,arms=['optimized','sanitized','Pilot','Wasm32'],mutation_failures=faults),
        rung3=dict(claimed=False,linked_library=linked_library,entry_controls=controls,comparison=results,prelayout_compile_only=device))
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
