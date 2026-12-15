"""Scratch-only private test overlay and differential replay."""
import collections, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
here = Path(__file__).resolve().parent
src = here.parent
root = src.parent
sys.path.insert(0, str(root/'oracle'))
from join import joined, library, import_records
from groups import sources

env = os.environ
tree = Path(env['RUST_TREE']).resolve()
work = Path(env['CARGO_TARGET_DIR']).resolve()/'lower_values'
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
overlay = work/'reference'
lower = overlay/'contract/lower/src'
laser = env['LASER']
commands = collections.defaultdict(list)
def run(name, *args, cwd=work, rung=2, refuse=False):
    print(name, flush=True)
    child=dict(env)
    if sys.platform=='darwin' and args[:2]==(laser,'test'):
        child['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    p = subprocess.run(args, cwd=cwd, env=child, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/(name+'.log')).write_text(p.stdout)
    commands[rung].append(' '.join(str(a).replace(str(work), '$WORK').replace(laser, 'laser')
                                   .replace(str(src), '.') for a in args))
    if (p.returncode!=0) != refuse:
        print(p.stdout[-3000:])
        sys.exit(f'{name} exited {p.returncode}')
    return p.stdout

def prepare():
    if not overlay.exists():
        shutil.copytree(tree, overlay, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    else:
        shutil.copytree(tree/'contract/lower', lower.parent, dirs_exist_ok=True, symlinks=True)
    (work/'answers.tsv').unlink(missing_ok=True)
    with (lower/'values.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod values_capture;\n')
    shutil.copy(here/'capture.rs', lower/'values/values_capture.rs')
    env['CL_VALUES_VECTORS'] = str(work/'answers.tsv')
    run('harvest', 'cargo','test','--offline','--locked','-p','contract-lower','--lib',
        'values::values_capture::harvest_values','--','--exact', cwd=overlay)
    assert '1 passed' in (work/'harvest.log').read_text()
    return (work/'answers.tsv').read_text()

def lit(raw):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(raw))+'"'

def tests(raw):
    groups = collections.defaultdict(list)
    for row in raw.splitlines():
        family, *a = row.split('\t')
        if family=='target':
            expr = f'cl_values_target_literal({lit(a[0])})=={a[1]}'
        else:
            raise ValueError(family)
        groups[family].append('  if not ('+expr+'): return false\n')
    return groups

def replay(groups):
    body = (here/'replay.lsrk').read_text()
    for family, checks in groups.items():
        for i in range(0,len(checks),12):
            body+=f'\npub fn test_cl_values_{family}_{i}() -> bool:\n  facets no_gc, fuel\n'
            body+=''.join(checks[i:i+12])+'  return true\n'
    return body

def program():
    prefix = library(syntax=True)+'\n'+'\n'.join(joined(p) for p in sources(root/'tags'))
    body = '\n'.join(joined(p) for p in sources(src))
    shutil.copy(root/'types.lsrk',work)
    return import_records(prefix+'\n'+body)+'\n'

def sha(data):
    return hashlib.sha256(data).hexdigest()

if __name__=='__main__':
    os.chdir(work)
    vectors = here/'vectors.tsv'
    if sys.argv[1:]==['capture']:
        vectors.write_text(prepare())
        sys.exit()
    bench=sys.argv[1:]==['bench']
    assert bench or not sys.argv[1:]
    raw = prepare()
    assert raw==vectors.read_text(), 'Rust vectors drifted'
    groups=tests(raw)
    code=program()
    Path('values.lsrk').write_text(code)
    verify=run('verify',laser,'verify','values.lsrk','--lean',rung=1)
    approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
    shutil.rmtree('abi',ignore_errors=True)
    run('native',laser,'build','values.lsrk','--release','--lean','--static-lib','libvalues.a','--emit-abi','abi',rung=1)
    rust_values=(tree/'contract/lower/src/values.rs').read_text()
    start=rust_values.index('fn target_literal(')
    Path('target.rs').write_text(rust_values[start:rust_values.index('\n}',start)+2])
    shutil.copy(here/'bench.rs',work)
    run('bench_build','rustc','--edition=2024','-O','bench.rs','-L','.','-l','static=values')
    if bench:
        opts=['-l'] if sys.platform=='darwin' else ['-v']
        print(run('samples','/usr/bin/time',*opts,'./bench','bench'))
        sys.exit()
    generated=int(run('generated','./bench').split()[1])
    assert generated>=1000000
    suite=code+replay(groups)
    Path('parity.lsrk').write_text(suite)
    result=run('parity',laser,'test','parity.lsrk')
    print(result[-250:])
    passed,n=map(int,re.search(r'(\d+)/(\d+) passed',result).groups())
    names=re.findall(r'^pub fn (test_cl_values_\w+)\(',suite,re.M)
    assert passed==n==len(names)>0 and '3-arm parity' in result
    Path('suite.lsrk').write_text(suite.replace('pub fn test_cl_values_', '@export_abi\npub fn test_cl_values_'))
    run('wasm',laser,'build','suite.lsrk','--target=wasm32','--release','--lean',
        *[a for name in names for a in ('--wasm-export','laser_'+name)])
    print(run('wasm_tests','node',here/'wasm.js',str(n)))
    seeds=[('target','if c<48 or c>57','if c<=48 or c>57')]
    for i,(key,old,new) in enumerate(seeds):
        impl=code[code.index("// HTML target names"): ]
        assert impl.count(old)==1,old
        Path('fault.lsrk').write_text(code[:-len(impl)]+impl.replace(old,new)+replay({key:groups[key]}))
        refused=run('fault'+str(i),laser,'test','fault.lsrk',refuse=True)
        assert 'FAIL test_cl_values_' in refused,refused[:500]
    evidence=dict(pins=dict(exact3=env['EXACT3_PIN'],laser=env['K_PIN']),
        compiler_sha256=sha(Path(shutil.which(laser)).read_bytes()),rust=subprocess.check_output(['rustc','--version'],text=True).strip(),
        host=platform.platform(),source_sha256=sha(code.encode()),vectors_sha256=sha(raw.encode()),
        rung1=dict(commands=commands[1],approved=approved,residual=total-approved),
        rung2=dict(commands=commands[2],vectors={k:len(v) for k,v in groups.items()},generated_targets=generated,tests=n,wasm_tests=n,mutations_refused=len(seeds)))
    (src/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
