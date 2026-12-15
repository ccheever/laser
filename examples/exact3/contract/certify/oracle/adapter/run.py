"""Install the public Rust shells into a scratch copy, retaining every test."""
from pathlib import Path
import fcntl,filecmp,os,re,shutil,subprocess,sys
here=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE'])
d=Path.cwd()
# Both ports run the prebuilt exact-cli from the shared Cargo target.
# Keep that binary unchanged until the last dependent test finishes.
gate=(d.parent/'port-contract-integration.lock').open('a')
fcntl.flock(gate,fcntl.LOCK_EX)
p=here.parents[1].name
prefix='vl' if p=='validate' else 'cc'
work=d/'integration'
def sync(src_dir,dst_dir):
    # Copy what differs, so cargo keeps fingerprints of unchanged crates.
    for dirpath,dirnames,filenames in os.walk(src_dir):
        dirnames[:]=[x for x in dirnames if x not in ('target','.git')]
        rel=Path(dirpath).relative_to(src_dir)
        (dst_dir/rel).mkdir(parents=True,exist_ok=True)
        for name in filenames:
            a,b=Path(dirpath)/name,dst_dir/rel/name
            if os.path.islink(a):
                if not os.path.islink(b) or os.readlink(a)!=os.readlink(b):
                    if b.exists() or os.path.islink(b):b.unlink()
                    os.symlink(os.readlink(a),b)
            elif not b.is_file() or not filecmp.cmp(a,b,shallow=False):
                shutil.copy2(a,b)
sync(tree,work)
base=work/'contract'/p
# The public comparison is generated into examples/ by compare_public after
# the crate tests; a copy left by an earlier run must not reach them.
(base/'examples'/('forward_'+p+'.rs')).unlink(missing_ok=True)
src=base/'src'
original=tree/'contract'/p
lib=(original/'src/lib.rs').read_text()
def add_lock_dependency(lock,package,dependency):
    start=lock.index(f'name = "{package}"')
    deps=lock.index('dependencies = [',start)
    end=lock.index(']',deps)
    names=re.findall(r'"([^"]+)"',lock[deps:end])+[dependency]
    return lock[:deps]+'dependencies = [\n'+''.join(f' "{n}",\n' for n in sorted(set(names)))+lock[end:]
# The comparison example reuses the harvest code: validate's compiles
# programs with the real compiler, certify's serializes certificates.
dev={'validate':('contract','contract = { path = "../cli" }'),'certify':('serde_json','serde_json = "1"')}[p]
(base/'Cargo.toml').write_text((original/'Cargo.toml').read_text()+'\n[dev-dependencies]\n'+dev[1]+'\n')
(work/'Cargo.lock').write_text(add_lock_dependency((tree/'Cargo.lock').read_text(),'contract-'+p,dev[0]))
if p=='validate':
    shell=lib[lib.index('#[derive'):lib.index('impl PlanValidationReport')]
    if (here/'dag.rs').exists():
        shell='pub mod dag;\n'+shell
        dag=(original/'src/dag.rs').read_text()
        (src/'dag.rs').write_text(dag[dag.index('use std'):dag.index('pub struct DagArena')]+(here/'dag.rs').read_text())
else:
    shell=lib[lib.index('#[derive'):lib.index('#[derive(Default)]')]
(src/'lib.rs').write_text(shell+(here/'lib.rs').read_text())
shutil.copy(here/'project.rs',src)
bindings=(d/(prefix+'.rs')).read_text()
if sys.argv[1:]==['poison']:
    # R9: the binding answers without calling K. Certify gets an Unknown
    # verdict with an empty reason (and requires_discharged true); validate
    # gets an empty report. The check requires the suites to fail.
    answer='[1,0,0,0, 0,0,0,0, 0,0,0,0, 0,0,0,0, 0,0,0,0]' if p=='certify' else '[]'
    head=f'pub fn {prefix}_run('
    at=bindings.index('{',bindings.index(head))+1
    bindings=bindings[:at]+f'\n    let skip: &[u8] = &{answer}; d[..skip.len()].copy_from_slice(skip); if !skip.is_empty() || d.len() > 0 {{ return Ok(skip.len() as u32); }}'+bindings[at:]
(src/'bindings.rs').write_text(bindings)
(base/'build.rs').write_text(f'''fn main() {{
    println!("cargo:rustc-link-search=native={d}");
    println!("cargo:rustc-link-lib=static={prefix}");
    println!("cargo:rerun-if-changed={d}/lib{prefix}.a");
}}
''')
if sys.argv[1:]==['prepare']:sys.exit(0)
if sys.argv[1:]==['stock']:
    work=d/'stock'
home=d/'home'
home.mkdir(exist_ok=True)
env=dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',HOME=str(home),CARGO_NET_OFFLINE='true',
         CARGO_HOME=os.environ.get('CARGO_HOME',str(Path.home()/'.cargo')),
         RUSTUP_HOME=os.environ.get('RUSTUP_HOME',str(Path.home()/'.rustup')),
         RUST_TEST_THREADS='3',EXACT_SESSION_TEST_PREBUILT='1')

def compare_public(strict=True):
    # A second pass through the Rust surface catches state and codec errors
    # that the raw K entry and the upstream tests could miss.
    examples=base/'examples'
    examples.mkdir(exist_ok=True)
    for f in (d/'stock'/'contract'/p/'examples').glob('fixture*'):
        shutil.copy(f,examples)
    shutil.copy(here/'project.rs',examples/'project.inc')
    source=(here.parent/'main.rs').read_text()
    expected=(d/'vectors.txt').read_text().splitlines()
    if p=='certify':
        # The private solver and the standalone dependency have no public
        # entry in this crate. Their full vectors run through cc_run.
        source=source[:source.index('#[path =')]+ 'fn extra() {\n'+source[source.index('    for op in ['):]
        source=source[:source.index('    let bogus:')]+source[source.index('    for limit in ['):]
        source=source.replace('    generated_linear();\n','',1)
        expected=[line for line in expected if bytes.fromhex(line[512:520])[0] not in (2,4)]
    name='forward_'+p
    (examples/(name+'.rs')).write_text(source)
    # Build first: a comparison that does not compile must fail, and must
    # not count as K-skipped answers differing (R9).
    build=['cargo','build','--offline','--locked','-p','contract-'+p,'--example',name]
    print(' '.join(build),flush=True)
    if subprocess.run(build,cwd=work,env=dict(env,CARGO_PROFILE_DEV_DEBUG='0')).returncode:
        sys.exit('public comparison '+name+' does not build')
    cmd=['cargo','run','--offline','--locked','-p','contract-'+p,'--example',name]
    print(' '.join(cmd),flush=True)
    r=subprocess.run(cmd,cwd=work,env=dict(env,CARGO_PROFILE_DEV_DEBUG='0'),stdout=subprocess.PIPE,text=True)
    got=r.stdout.splitlines()
    if not strict:
        # Per request op: how many public vectors differ, counting a panic
        # that ends the run as a difference on every remaining vector.
        ops={}
        for i,line in enumerate(expected):
            op=bytes.fromhex(line.split(' ')[0])[256]
            n,m=ops.get(op,(0,0))
            ops[op]=(n+1,m+(i>=len(got) or got[i]!=line))
        return ops
    assert r.returncode==0 and len(got)==len(expected) and got
    for i,(before,after) in enumerate(zip(expected,got)):
        assert before==after,('public adapter mismatch',i,before[-200:],after[-200:])
    print(len(got),'public vectors via Rust adapter',flush=True)

if sys.argv[1:]==['compare']:
    compare_public()
    sys.exit(0)

if sys.argv[1:]==['poison']:
    # Exit 0 only when skipping K changes the answer of every public entry.
    full=['cargo','test','--no-fail-fast','-p','contract-'+p,'--offline','--locked']
    print(' '.join(full),flush=True)
    tests=subprocess.run(full,cwd=work,env=env).returncode
    unaffected=[]
    for op,(n,m) in sorted(compare_public(strict=False).items()):
        print(f'K skipped, request op {op}: {m} of {n} public vectors differ',flush=True)
        if m==0:unaffected.append(op)
    print('crate tests with K skipped:','failed' if tests else 'passed',flush=True)
    if unaffected:
        print('R9: request ops',unaffected,'give the Rust answer with K skipped',flush=True)
        sys.exit(1)
    print('public comparison failed with K skipped',flush=True)
    sys.exit(0)

for cmd in [['test','--no-fail-fast','-p','contract-'+p],
            ['build','--profile','test','-p','exact-cli','--bins'],
            ['test','--no-fail-fast','-p','exact-session-verify']]:
    full=['cargo',*cmd,'--offline','--locked']
    print(' '.join(full),flush=True)
    subprocess.run(full,cwd=work,env=env,check=True)
    if cmd[-1]=='contract-'+p and work.name=='integration':compare_public()
