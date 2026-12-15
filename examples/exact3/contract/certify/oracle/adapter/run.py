"""Install the public Rust shells into a scratch copy, retaining every test."""
from pathlib import Path
import fcntl,os,shutil,subprocess,sys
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
if not work.exists():shutil.copytree(tree,work,symlinks=True)
base=work/'contract'/p
src=base/'src'
original=tree/'contract'/p
lib=(original/'src/lib.rs').read_text()
if p=='validate':
    shell=lib[lib.index('#[derive'):lib.index('impl PlanValidationReport')]
    if (here/'dag.rs').exists():
        shell='pub mod dag;\n'+shell
        dag=(original/'src/dag.rs').read_text()
        (src/'dag.rs').write_text(dag[dag.index('use std'):dag.index('pub struct DagArena')]+(here/'dag.rs').read_text())
else:
    shell=lib[lib.index('#[derive'):lib.index('#[derive(Default)]')]
    manifest=base/'Cargo.toml'
    manifest.write_text((original/'Cargo.toml').read_text()+'\nserde_json = "1"\n')
    lock=work/'Cargo.lock'
    text=(tree/'Cargo.lock').read_text()
    i=text.index(' "serde",',text.index('name = "contract-certify"'))
    lock.write_text(text[:i]+' "serde_json",\n'+text[i:])
(src/'lib.rs').write_text(shell+(here/'lib.rs').read_text())
shutil.copy(here/'project.rs',src)
shutil.copy(d/(prefix+'.rs'),src/'bindings.rs')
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

def compare_public():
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
        expected=[line for line in expected if bytes.fromhex(line[512:520])[0] not in (2,4)]
    name='forward_'+p
    (examples/(name+'.rs')).write_text(source)
    cmd=['cargo','run','--offline','--locked','-p','contract-'+p,'--example',name]
    print(' '.join(cmd),flush=True)
    got=subprocess.check_output(cmd,cwd=work,env=dict(env,CARGO_PROFILE_DEV_DEBUG='0'),text=True).splitlines()
    assert len(got)==len(expected) and got
    for i,(before,after) in enumerate(zip(expected,got)):
        assert before==after,('public adapter mismatch',i,before[-200:],after[-200:])
    print(len(got),'public vectors via Rust adapter',flush=True)

if sys.argv[1:]==['compare']:
    compare_public()
    sys.exit(0)

for cmd in [['test','--no-fail-fast','-p','contract-'+p],
            ['build','--profile','test','-p','exact-cli','--bins'],
            ['test','--no-fail-fast','-p','exact-session-verify']]:
    full=['cargo',*cmd,'--offline','--locked']
    print(' '.join(full),flush=True)
    subprocess.run(full,cwd=work,env=env,check=True)
    if cmd[-1]=='contract-'+p and work.name=='integration':compare_public()
