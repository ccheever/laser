from pathlib import Path
import dispatch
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
    return '\n'.join(Path(f).read_text() for f in Path('order').read_text().splitlines()) + '\n'

def lit(data):
    return 'b"' + ''.join(chr(x) if 32 <= x < 127 and x not in (34,92) else f'\\x{x:02x}' for x in data) + '"'

def paths(rows):
    tests = Path('oracle/paths.lsrk').read_text()
    for i, row in enumerate(rows):
        name, names, path, present, result = row.split('\t')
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
    if len(result['entries'])!=1 or result['entries'][0]['status']!='complete':
        raise ValueError(str(result)[:1200])
    if fail:
        if result['ok'] or not result['failed']: raise ValueError('mutation survived')
        return result['failed']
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
    entries=dispatch.harvest(run,here)
    if mode==['harvest']: Path('oracle/entries.tsv').write_text(entries)
    elif entries!=Path('oracle/entries.tsv').read_text(): raise ValueError('entry oracle changed')
    vectors = run(['./paths'])
    if mode == ['harvest']:
        Path('oracle/paths.tsv').write_text(vectors)
    elif vectors!=Path('oracle/paths.tsv').read_text():
        raise ValueError('unmodified crate path answers differ')
    return [' '.join(cmd),'rustc --edition=2021 oracle/paths.rs with exact_apple_tool','./paths','rustc --edition=2021 oracle/entries.rs && ./entries <entry> <flags> <answer> <name>']

def main():
    src=source()
    if mode==['bench']:
        from bench import bench
        return bench(src,build,run,work)
    if mode!=['replay']:
        snap=max(Path('../../../base/snapshot').glob('[0-9]*'))
        if Path('vendor/base/007/text.lsrk').read_bytes()!=(snap/'text.lsrk').read_bytes():
            raise ValueError('update base text')
        print('base text matches',snap.name,flush=True)
        commands=harvest()
        if mode==['harvest']: return
    rows=Path('oracle/paths.tsv').read_text().splitlines()
    tests=paths(rows)+dispatch.tests(lit)
    n=tests.count('pub fn test_at_products_')
    if mode==['replay']:
        test(src+tests,n)
        return
    library=build(src)
    test(src+tests,n)
    wasm=build(src+tests.replace('pub fn test_', '@export_abi\npub fn test_'),True)
    print(run(['node',here/'oracle/wasm.js','products.wasm',str(n)]))
    faults={}
    for a,b in [('present and not','present and'),('if need>','if need>='),('name[0]==47','name[0]!=47'),('action: 8,','action: 1,'),('if linked:', 'if not linked:'),('if failed: return 2','if failed: return 0'),('if (request&1024)!=0','if (request&1024)==0')]:
        if src.count(a)!=1: raise ValueError(a)
        faults[a]=test(src.replace(a,b)+tests,n,True)
    evidence=dict(compiler_pin=env['K_PIN'],rust_pin=env['EXACT3_PIN'],rustc=run(['rustc','--version']).strip(),
        host=platform.platform(),source_sha256=hashlib.sha256(src.encode()).hexdigest(),
        rung1=[library,wasm],rung2=dict(commands=commands+['laser test replay.lsrk --json','node oracle/wasm.js products.wasm '+str(n)],
        dispatch_vectors=len(Path('oracle/entries.tsv').read_text().splitlines()),directory_vectors=len(rows),passed_per_arm=n,arms=['optimized','sanitized','Pilot','Wasm32'],mutation_failures=faults),
        rung3=dict(claimed=False))
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
