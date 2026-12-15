"""Rebuild the unmodified oracle and replay its projections on every backend."""
from pathlib import Path
import hashlib, json, os, platform, re, shutil, struct, subprocess, sys, tempfile
from join import src, lower, library, order

oracle = src/'oracle'
env = os.environ
laser = env['LASER']
target = Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix='collections.', dir=target))
env['TMPDIR'] = str(work)
print(work, flush=True)
mode = sys.argv[1:]
vectors = oracle/'vectors.jsonl'
commands = []

def run(*cmd, cwd=work, label=None, reject=False):
    commands.append(' '.join(map(str, cmd)).replace(str(work),'$BUILD').replace(str(target),'$CARGO_TARGET_DIR').replace(str(src),'$GROUP').replace(laser,'laser'))
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if label:
        (work/(label+'.log')).write_text(p.stdout)
    if (p.returncode != 0) != reject or (reject and 'FAIL test_cl_' not in p.stdout):
        print(p.stdout[-3000:],flush=True)
        sys.exit(f'unexpected exit {p.returncode} for {label or cmd[0]}')
    return p.stdout

def lit(s):
    if isinstance(s,list):
        s = b''.join(struct.pack('<I',w) for w in s)
    elif isinstance(s,str):
        s = s.encode()
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92) else f'\\x{x:02x}' for x in s)+'"'

def suite(rows):
    code = (oracle/'replay.lsrk').read_text()
    for i,line in enumerate(rows):
        tag,*values = json.loads(line)
        labels = {'port':'ds a b text expect'}[tag].split()
        args = ', '.join(f'{k}: {lit(v)}' for k,v in zip(labels,values,strict=True))
        code += f'\npub fn test_cl_col_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n  return cl_col_test_{tag}({args})\n'
    return code

def parity(source, tests, label, reject=False):
    (work/(label+'.lsrk')).write_text(source+'\n'+tests)
    out = run(laser,'test',label+'.lsrk',label=label,reject=reject)
    if not reject:
        print(out,flush=True)
        n,total = map(int,re.search(r'(\d+)/(\d+) passed',out).groups())
        assert '3-arm parity' in out and n==total and n>0
        return n

source = library()
if mode==['replay']:
    parity(source,suite(vectors.read_text().splitlines()),'parity')
    sys.exit(0)

tree = Path(env['RUST_TREE']).resolve()
manifest = tree/'contract/lower'
env['CARGO_MANIFEST_DIR']=str(manifest)
tests = ['origin_lowering','origin_row_kinds','origin_set','served_lowering']
def harness():
    output=run('cargo','test','--offline','--locked','-p','contract-lower','--no-run',
               '--test','origin_lowering','--message-format=json',cwd=tree,label='cargo')
    deps={}
    paths=set()
    for row in map(json.loads,filter(lambda line:line.startswith('{'),output.splitlines())):
        for f in row.get('filenames',[]):
            paths.add(Path(f).parent)
            if f.endswith('.rlib'):
                deps[row['target']['name']]=f
                paths.add(Path(f).parent)
    args = ['rustc','--edition=2021','--test','harvest.rs','-o','harvest']
    for d in sorted(paths):
        args.extend(['-L',f'dependency={d}'])
    for name in ['serde_json','sha2','exact_plan','contract_syntax','contract_types','contract_analyze','contract_lower']:
        args.extend(['--extern',f'{name}={deps[name]}'])
    root=(oracle/'harvest.rs').read_text()
    for t in tests:
        f=manifest/'tests'/(t+'.rs')
        code=f.read_text().replace('contract_syntax::parse(', 'crate::parse(').replace('contract_syntax::fmt::format(', 'crate::format(')
        code=code.replace('"../../', '"'+str(f.parent)+'/../../')
        (work/f.name).write_text(code)
        root+=f'\nmod {t};\n'
    (work/'harvest.rs').write_text(root)
    run(*args,label='compile_harvest')
    res=run('./harvest','--test-threads=1',label='harvest')
    inputs=(work/'inputs').read_text().splitlines()
    cases={json.loads(row)[0] for row in inputs}
    assert int(re.search(r'(\d+) passed',res)[1])==len(cases)
    shutil.copyfile(oracle/'vectors.rs',work/'vectors.rs')
    run('rustc','--edition=2021','vectors.rs','-o','vectors',*args[6:],label='compile_vectors')
    raw=run('./vectors',label='vectors')
    counts=dict(cases=len(cases),calls=len(inputs),distinct=len(set(json.loads(row)[1] for row in inputs)))
    print(counts,flush=True)
    return raw,counts

if mode not in ([],['record'],['bench']): sys.exit('usage: ./check.sh [bench|replay|record]')
if mode!=['bench']:
    raw,counts=harness()
    if mode==['record']:
        vectors.write_text(raw)
        sys.exit(0)
    if vectors.read_text()!=raw: sys.exit('reference drift, inspect vectors.log')

(work/'collections.lsrk').write_text(source)
verify=run(laser,'verify','collections.lsrk','--lean',label='verify')
approved,sites=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
run(laser,'build','collections.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libcollections.a',label='native')
abi=['rustc','--edition=2021','--crate-name','cl_ffi','--crate-type=rlib','abi/collections.rs','-O','-L','.','-l','static=collections','-o','libcl_ffi.rlib']
run(*abi,label='ffi')
if mode==['bench']:
    artifacts=run('cargo','test','--offline','--locked','--release','--test','origin_lowering','--no-run','--message-format=json','-p','contract-lower',cwd=tree,label='reference')
    flags=[]
    for row in map(json.loads,filter(lambda line:line.startswith('{'),artifacts.splitlines())):
        for f in row.get('filenames',[]):
            flags.extend(["-L",f"dependency={Path(f).parent}"])
            if f.endswith('.rlib'):
                flags.extend(['-L',f'dependency={Path(f).parent}'])
                name=row['target']['name']
                if name in ('contract_lower','contract_syntax'):
                    flags.extend(['--extern',f'{name}={f}'])
    run('rustc','--edition=2021','-O','-C','panic=abort',oracle/'bench.rs','-o','bench','--extern','cl_ffi=libcl_ffi.rlib',*flags,label='bench_compile')
    print(run('/usr/bin/time','-f','peak_rss_kib=%M','./bench',label='bench'))
    sys.exit(0)
replay=suite(raw.splitlines())
total=parity(source,replay,'parity')
mutations=[('port','if decls[0]!=0 or decls[6]!=0','if decls[0]!=0 and decls[6]!=0'),
           ('port','at=7','at=1'),('port','if row.len<9: return 2','if row.len<9: return 5')]
for i,(module,before,after) in enumerate(mutations):
    piece=(src/(module+'.lsrk')).read_text()
    assert piece.count(before)==1
    parity(source.replace(piece,piece.replace(before,after)),replay,f'mut{i}',True)
wasm=replay.replace('pub fn test_cl_', '@export_abi\npub fn test_cl_')
names=re.findall('pub fn (test_cl_\\w+)\\(',wasm)
assert len(names)==total
(work/'suite.lsrk').write_text(source+'\n'+wasm)
run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',
    *[x for name in names for x in ('--wasm-export','laser_'+name)],label='wasm')
print(run('node',oracle/'wasm.js',str(total),label='wasm_run'),flush=True)
pin=Path(env['KPORT'])/'compiler-pin' if 'KPORT' in env else None
exact=run('git','rev-parse','HEAD',cwd=tree).strip() if (tree/'.git').exists() else env['EXACT3_PIN']
info=dict(exact3=exact,laser=pin.read_text().strip() if pin else env['K_PIN'],
          compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
          rust=run('rustc','--version').strip(),host=platform.platform(),
          source_sha256=hashlib.sha256(source.encode()).hexdigest(),vectors_sha256=hashlib.sha256(raw.encode()).hexdigest(),
          rung1=dict(approved=approved,residual=sites-approved),rung2=dict(harvest=counts,vectors=len(raw.splitlines()),tests=total,wasm=total,mutations=len(mutations)),
          commands=commands)
(src/'evidence.json').write_text(json.dumps(info,indent=2)+'\n')
