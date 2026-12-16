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
# R9 per entry: in the poison build every public fn of the adapter names
# itself on entry, and the binding skips K for calls made under the entry
# named by PORT_R9_ENTRY (none when unset). PORT_R9_IMMUNE leaves one entry
# unnamed: the control in which that entry returns Rust's answer.
def entries(text):
    found=[]
    for m in re.finditer(r'\bpub fn (\w+)',text):
        i,depth=text.index('(',m.end()),0
        while True:
            depth+={'(':1,')':-1}.get(text[i],0)
            if depth==0:break
            i+=1
        found.append((m.group(1),text.index('{',i)))
    return found
def instrument(text):
    for name,at in reversed(entries(text)):
        text=text[:at+1]+f' let _r9 = bindings::r9_enter("{name}");'+text[at+1:]
    return text
if p=='validate':
    shell=lib[lib.index('#[derive'):lib.index('impl PlanValidationReport')]
    if (here/'dag.rs').exists():
        shell='pub mod dag;\n'+shell
        dag=(original/'src/dag.rs').read_text()
        body=(here/'dag.rs').read_text()
        if sys.argv[1:]==['poison']:body=instrument(body)
        (src/'dag.rs').write_text(dag[dag.index('use std'):dag.index('pub struct DagArena')]+body)
else:
    shell=lib[lib.index('#[derive'):lib.index('#[derive(Default)]')]
poison=sys.argv[1:]==['poison']
adapter_files=[f for f in ('lib.rs','dag.rs') if (here/f).exists()]
names=[n for f in adapter_files for n,_ in entries((here/f).read_text())]
assert len(names)==len(set(names)),names
(src/'lib.rs').write_text(shell+(instrument if poison else str)((here/'lib.rs').read_text()))
shutil.copy(here/'project.rs',src)
if (here/'tape.inc').exists():shutil.copy(here/'tape.inc',src)
bindings=(d/(prefix+'.rs')).read_text()
if poison:
    # R9: under the poisoned entry each binding answers without calling K.
    # Certify gets an Unknown verdict with an empty reason (and
    # requires_discharged true); validate gets an empty answer. The check
    # requires the suites or the public comparison to fail.
    answer='[1,0,0,0, 0,0,0,0, 0,0,0,0, 0,0,0,0, 0,0,0,0]' if p=='certify' else '[]'
    for head in [h for h in (f'pub fn {prefix}_run(',f'pub fn {prefix}_resume(') if h in bindings]:
        at=bindings.index('{',bindings.index(head))+1
        bindings=bindings[:at]+f'\n    if super::r9_poisoned() {{ let skip: &[u8] = &{answer}; d[..skip.len()].copy_from_slice(skip); return Ok(skip.len() as u32); }}'+bindings[at:]
    bindings+='''
thread_local! {
    static R9_STACK: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
}
pub(crate) struct R9Guard(bool);
impl Drop for R9Guard {
    fn drop(&mut self) {
        if self.0 {
            R9_STACK.with(|s| s.borrow_mut().pop());
        }
    }
}
pub(crate) fn r9_enter(name: &'static str) -> R9Guard {
    let named = std::env::var("PORT_R9_IMMUNE").map_or(true, |v| v != name);
    if named {
        R9_STACK.with(|s| s.borrow_mut().push(name));
    }
    R9Guard(named)
}
fn r9_poisoned() -> bool {
    std::env::var("PORT_R9_ENTRY").is_ok_and(|e| R9_STACK.with(|s| s.borrow().iter().any(|n| *n == e)))
}
'''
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

def compare_public(strict=True,env=env):
    # A second pass through the Rust surface catches state and codec errors
    # that the raw K entry and the upstream tests could miss.
    examples=base/'examples'
    examples.mkdir(exist_ok=True)
    for f in (d/'stock'/'contract'/p/'examples').glob('fixture*'):
        shutil.copy(f,examples)
    shutil.copy(here/'project.rs',examples/'project.inc')
    if (here/'tape.inc').exists():
        shutil.copy(here/'tape.inc',examples)
        shutil.copy(here.parent/'arb.rs',examples/'arb.inc')
    source=(here.parent/'main.rs').read_text()
    expected=(d/'vectors.txt').read_text().splitlines()
    # The example runs in the dev profile, with overflow checks: compare
    # the harvest made there, not the one made without them (`wrap`).
    wrapped=d/'vectors-wrap.txt'
    if wrapped.exists():
        expected=expected[:len(expected)-len(wrapped.read_text().splitlines())]
    if p=='certify':
        # The private solver and the standalone dependency have no public
        # entry in this crate. Their full vectors run through cc_run.
        source=source[:source.index('#[path =')]+ 'fn extra() {\n'+source[source.index('    for op in ['):]
        source=source[:source.index('    let bogus:')]+source[source.index('    for limit in ['):]
        source=source.replace('    generated_linear();\n','',1)
        # Op 5 (the Debug text alone) has no public entry either.
        source=source.replace('    debug_cases();\n','',1).replace('    wrap_cases();\n','',1)
        source=source.replace('    if wrap_mode() {\n        return;\n    }\n','',1)
        expected=[line for line in expected if bytes.fromhex(line[512:520])[0] not in (2,4,5)]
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

# Public fns that construct the caller's loan and call no K body.
NO_K={'certify':{'new':'CertifySession::new allocates an empty session loan',
                 'with_step_limit':'CertifySession::with_step_limit stores the limit K reads per call'},
      'validate':{}}[p]
if poison:
    # For each adapter entry, skip K under that entry alone: the crate tests
    # or the public comparison must change. Then the control: the same run
    # with the entry immune, as if it returned Rust's answer, must change
    # nothing, so the check refuses that bypass. Exit 0 only when both hold
    # for every entry that calls K.
    full=['cargo','test','--no-fail-fast','-p','contract-'+p,'--offline','--locked']
    subprocess.run([*full,'--no-run'],cwd=work,env=env,check=True)
    def observe(extra):
        e=dict(env,**extra)
        tests=subprocess.run(full,cwd=work,env=e,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode
        ops=compare_public(strict=False,env=e)
        return tests!=0,sum(m for n,m in ops.values()),sum(n for n,m in ops.values())
    missed,controls=[],[]
    for name in names:
        if name in NO_K:
            print(f'R9 entry {name}: calls no K ({NO_K[name]})',flush=True)
            continue
        failed,m,n=observe({'PORT_R9_ENTRY':name})
        print(f'R9 entry {name} skipped: crate tests {"failed" if failed else "passed"}, {m} of {n} public vectors differ',flush=True)
        if not failed and m==0:missed.append(name)
        failed,m,n=observe({'PORT_R9_ENTRY':name,'PORT_R9_IMMUNE':name})
        print(f'R9 control {name} returns Rust\'s answer: crate tests {"failed" if failed else "passed"}, {m} of {n} public vectors differ',flush=True)
        if failed or m:controls.append(name)
    checked=len(names)-len(NO_K)
    print(f'R9: {len(names)} adapter entries, {checked} call K, {checked-len(missed)} refused when K is skipped; {checked-len(controls)} of {checked} controls refused',flush=True)
    if missed or controls:
        print('R9: entries',missed,'give the Rust answer with K skipped; controls',controls,'changed an answer',flush=True)
        sys.exit(1)
    sys.exit(0)

for cmd in [['test','--no-fail-fast','-p','contract-'+p],
            ['build','--profile','test','-p','exact-cli','--bins'],
            ['test','--no-fail-fast','-p','exact-session-verify']]:
    full=['cargo',*cmd,'--offline','--locked']
    print(' '.join(full),flush=True)
    subprocess.run(full,cwd=work,env=env,check=True)
    if cmd[-1]=='contract-'+p and work.name=='integration':compare_public()
